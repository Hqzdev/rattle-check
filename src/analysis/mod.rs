mod expression;

use anyhow::{Context, Result, bail, ensure};
use clap::ValueEnum;
use expression::{Model, field};
use ignore::WalkBuilder;
use rattle_check::Rule;
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::Path};
use tree_sitter::{Node, Parser};

pub enum Mode {
    Scan,
    Scout,
    Map,
    Verify,
    Hunt(Option<(String, Rule, u8)>),
}

#[derive(Clone, Copy, serde::Serialize)]
struct Check {
    rule: Rule,
    max_a: u8,
    max_b: u8,
}

impl Check {
    fn parse(raw: &str) -> Result<Self> {
        let args = raw.split_whitespace().collect::<Vec<_>>();
        ensure!(
            args.len() == 3,
            "Expected // rattle-check: RULE MAX_A MAX_B"
        );
        Ok(Self {
            rule: Rule::from_str(args[0], false).map_err(anyhow::Error::msg)?,
            max_a: args[1].parse()?,
            max_b: args[2].parse()?,
        })
    }

    fn run(self, model: &Model<'_>) -> Result<Value> {
        let mut cases = 0u32;
        let mut differences = 0u32;
        let mut witness = None;
        for a in 0..=u32::from(self.max_a) {
            for b in 0..=u32::from(self.max_b) {
                let Some(expected) = self.rule.expected(a, b) else {
                    continue;
                };
                let observed = model.eval(a, b).with_context(|| format!("At ({a}, {b})"))?;
                cases += 1;
                if observed != f64::from(expected) {
                    differences += 1;
                    witness.get_or_insert_with(
                        || json!({"inputs":[a,b],"expected":expected,"observed":observed}),
                    );
                }
            }
        }
        ensure!(cases != 0, "Empty input domain");
        Ok(
            json!({"status":if differences==0 {"matched"} else {"mismatch"},"cases":cases,"differences":differences,"witness":witness}),
        )
    }
}

fn rule_comment<'a>(node: Node<'_>, source: &'a str) -> Option<&'a str> {
    if !matches!(node.kind(), "comment" | "line_comment") {
        return None;
    }
    let before = &source[..node.start_byte()];
    if !before.rsplit('\n').next()?.trim().is_empty() {
        return None;
    }
    source[node.byte_range()]
        .trim()
        .strip_prefix("// rattle-check:")
}

fn declaration<'a>(node: Node<'a>, source: &'a str) -> Option<&'a str> {
    let mut at = node;
    while let Some(parent) = at.parent() {
        if !matches!(
            parent.kind(),
            "export_statement"
                | "lexical_declaration"
                | "variable_declarator"
                | "variable_declaration"
        ) {
            break;
        }
        at = parent;
    }
    let comment = at.prev_named_sibling()?;
    if comment.start_position().row + 1 != at.start_position().row
        || !source[comment.end_byte()..at.start_byte()]
            .trim()
            .is_empty()
    {
        return None;
    }
    rule_comment(comment, source)
}

#[derive(Default)]
struct Inventory {
    files: usize,
    functions: Vec<Value>,
    issues: Vec<String>,
    budget: usize,
}

impl Inventory {
    fn inspect(&mut self, path: &Path, mode: &Mode) -> Result<()> {
        let extension = path.extension().and_then(|s| s.to_str());
        let language = match extension {
            Some("rs") => tree_sitter_rust::LANGUAGE,
            Some("ts") => tree_sitter_typescript::LANGUAGE_TYPESCRIPT,
            Some("tsx") => tree_sitter_typescript::LANGUAGE_TSX,
            _ => return Ok(()),
        };
        ensure!(fs::metadata(path)?.len() <= 2_097_152, "File exceeds 2 MiB");
        let source = fs::read_to_string(path)?;
        let mut parser = Parser::new();
        parser.set_language(&language.into())?;
        let tree = parser.parse(&source, None).context("Parser failed")?;
        self.files += 1;
        ensure!(!tree.root_node().has_error(), "Syntax error");
        let mut stack = vec![tree.root_node()];
        let mut attached = 0;
        let mut count = 0;
        while let Some(node) = stack.pop() {
            let mut cursor = node.walk();
            stack.extend(node.named_children(&mut cursor));
            count += usize::from(rule_comment(node, &source).is_some());
            let id = match node.kind() {
                "function_item" | "function_declaration" | "method_definition" => {
                    node.child_by_field_name("name")
                }
                "arrow_function" | "function_expression" => node
                    .parent()
                    .filter(|n| n.kind() == "variable_declarator")
                    .and_then(|n| n.child_by_field_name("name")),
                _ => continue,
            };
            let Some(id) = id else { continue };
            let name = &source[id.byte_range()];
            let line = id.start_position().row + 1;
            let raw = declaration(node, &source);
            attached += usize::from(raw.is_some());
            let selected = match mode {
                Mode::Hunt(Some((target, rule, bound))) => {
                    if target != name {
                        continue;
                    }
                    Some(Ok(Check {
                        rule: *rule,
                        max_a: *bound,
                        max_b: *bound,
                    }))
                }
                _ => raw.map(Check::parse),
            };
            let mut row = json!({"file":path,"name":name,"line":line,"status":"unassessed"});
            let params = field(node, "parameters")
                .map(|p| p.named_child_count())
                .unwrap_or(0);
            row["parameters"] = json!(params);
            if let Some(request) = selected {
                let outcome = request.and_then(|check| {
                    row["check"] = json!(check);
                    if matches!(mode, Mode::Scout) {
                        return Ok(json!({"status":"declared"}));
                    }
                    let cost = (usize::from(check.max_a) + 1) * (usize::from(check.max_b) + 1);
                    self.budget = self
                        .budget
                        .checked_sub(cost)
                        .context("Run exceeds 2 million input pairs")?;
                    let model = Model::parse(node, &source, extension == Some("rs"))?;
                    check.run(&model)
                });
                match outcome {
                    Ok(Value::Object(fields)) => {
                        for (k, v) in fields {
                            row[k] = v
                        }
                    }
                    Err(e) => {
                        row["status"] = json!("incomplete");
                        row["reason"] = json!(format!("{e:#}"));
                    }
                    _ => bail!("Invalid check result"),
                }
            } else if matches!(mode, Mode::Scout) {
                row["status"] = json!(if Model::parse(node, &source, extension == Some("rs"))
                    .is_ok()
                {
                    "candidate"
                } else {
                    "manual-review"
                });
            }
            self.functions.push(row);
        }
        ensure!(
            count == attached,
            "Expected one function immediately after each rule ({count} comments, {attached} matches)"
        );
        Ok(())
    }

    fn load(path: &Path, mode: &Mode) -> Result<Self> {
        ensure!(path.exists(), "Path does not exist: {}", path.display());
        let mut result = Self {
            budget: 2_000_000,
            ..Default::default()
        };
        let walk = WalkBuilder::new(path)
            .follow_links(false)
            .filter_entry(|entry| {
                entry.depth() == 0
                    || !matches!(
                        entry.file_name().to_str(),
                        Some("target" | "node_modules" | "vendor" | "dist")
                    )
            })
            .build();
        for entry in walk {
            let entry = entry?;
            if !entry.file_type().is_some_and(|ty| ty.is_file()) {
                continue;
            }
            let file = entry.path();
            if let Err(err) = result.inspect(file, mode) {
                result.issues.push(format!("{}: {err:#}", file.display()));
            }
        }
        result.functions.sort_by_key(|r| {
            (
                r["file"].as_str().unwrap_or_default().to_owned(),
                r["line"].as_u64(),
            )
        });
        result.issues.sort();
        if matches!(mode, Mode::Hunt(Some(_))) {
            ensure!(
                result.functions.len() == 1,
                "Expected one matching function, got {}. {:?}",
                result.functions.len(),
                result.issues
            );
        }
        Ok(result)
    }
}

pub fn run(path: &Path, mode: Mode) -> Result<Value> {
    let Inventory {
        files,
        mut functions,
        issues,
        ..
    } = Inventory::load(path, &mode)?;
    let count = functions.len();
    let total = |status: &str| {
        functions
            .iter()
            .filter(|row| row["status"] == status)
            .count()
    };
    let matched = total("matched");
    let mismatches = total("mismatch");
    let incomplete = total("incomplete");
    let mut report = json!({"files":files,"functions":count,"matched":matched,"mismatches":mismatches,"incomplete":incomplete,
        "issues":issues,"ok":matched>0 && mismatches+incomplete==0 && issues.is_empty()});
    if matches!(mode, Mode::Map) {
        let mut by_file: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
        for row in functions {
            let counts = by_file
                .entry(row["file"].as_str().context("File missing")?.to_owned())
                .or_default();
            *counts
                .entry(row["status"].as_str().context("Status missing")?.to_owned())
                .or_default() += 1;
        }
        report["coverage"] = json!(by_file);
    } else {
        if !matches!(mode, Mode::Scout) {
            functions.retain(|f| f["status"] != "unassessed");
        }
        report["results"] = json!(functions);
    }
    Ok(report)
}

pub fn diff(before: &Path, after: &Path) -> Result<Value> {
    let snapshot = |path: &Path| -> Result<BTreeMap<String, Value>> {
        ensure!(path.is_file(), "Expected a source file");
        let inventory = Inventory::load(path, &Mode::Scout)?;
        ensure!(
            inventory.files == 1 && inventory.issues.is_empty(),
            "Cannot compare {}: {:?}",
            path.display(),
            inventory.issues
        );
        let mut map = BTreeMap::new();
        for row in inventory.functions {
            ensure!(
                row["status"] != "incomplete",
                "Invalid rule: {}",
                row["reason"]
            );
            let name = row["name"].as_str().context("Name missing")?.to_owned();
            ensure!(
                map.insert(name.clone(), row["check"].clone()).is_none(),
                "Ambiguous name {name}"
            );
        }
        Ok(map)
    };
    let old = snapshot(before)?;
    let new = snapshot(after)?;
    let mut changes = Vec::new();
    for name in old
        .keys()
        .chain(new.keys())
        .collect::<std::collections::BTreeSet<_>>()
    {
        let a = old.get(name).unwrap_or(&Value::Null);
        let b = new.get(name).unwrap_or(&Value::Null);
        if a != b {
            let kind = if b.is_null() {
                "removed"
            } else if a.is_null() {
                "added"
            } else {
                "changed"
            };
            changes.push(json!({"function":name,"kind":kind,"before":a,"after":b}));
        }
    }
    Ok(json!({"declaration_changes":changes}))
}
