//! Lower a small, pure subset of two languages. Never execute the scanned project.
use anyhow::{Result, bail, ensure};
use tree_sitter::Node;

pub(super) fn field<'a>(node: Node<'a>, key: &str) -> Result<Node<'a>> {
    node.child_by_field_name(key)
        .ok_or_else(|| anyhow::anyhow!("Missing {key} on {}", node.kind()))
}

fn single(node: Node<'_>) -> Result<Node<'_>> {
    ensure!(
        node.named_child_count() == 1,
        "Expected one expression in {}",
        node.kind()
    );
    node.named_child(0)
        .ok_or_else(|| anyhow::anyhow!("empty expression"))
}

#[derive(Clone, Copy)]
pub(super) enum Numbers {
    U32,
    Usize,
    Js,
}

impl Numbers {
    fn checked(self, value: f64) -> Result<f64> {
        let limit = match self {
            Self::U32 => u32::MAX as f64,
            _ => 9_007_199_254_740_991.0,
        };
        ensure!(
            value.is_finite() && value.abs() <= limit,
            "Result outside modeled range"
        );
        ensure!(
            matches!(self, Self::Js) || value >= 0.0,
            "Unsigned underflow"
        );
        Ok(value)
    }
}

pub(super) struct Model<'a> {
    numbers: Numbers,
    body: Expr<'a>,
}

enum Expr<'a> {
    Arg(usize),
    Const(f64),
    Binary(&'a str, Box<Expr<'a>>, Box<Expr<'a>>),
    Select(Box<Expr<'a>>, Box<Expr<'a>>, Box<Expr<'a>>),
    Math(&'a str, Box<Expr<'a>>),
}

impl<'a> Model<'a> {
    pub fn parse(node: Node<'a>, source: &'a str, rust: bool) -> Result<Self> {
        let mut cursor = node.walk();
        ensure!(
            !node.children(&mut cursor).any(|child| matches!(
                child.kind(),
                "async" | "*" | "get" | "set"
            ) || (child.kind() == "function_modifiers"
                && source[child.byte_range()]
                    .split_whitespace()
                    .any(|token| token == "async"))),
            "Expected a synchronous function"
        );
        let params = field(node, "parameters")?;
        ensure!(
            params.named_child_count() == 2,
            "Expected two typed parameters"
        );
        ensure!(
            node.child_by_field_name("type_parameters").is_none(),
            "Generic function"
        );
        let mut names = [""; 2];
        let mut kind = None;
        for (idx, name) in names.iter_mut().enumerate() {
            let parameter = params
                .named_child(idx)
                .ok_or_else(|| anyhow::anyhow!("Missing argument"))?;
            ensure!(
                matches!(parameter.kind(), "parameter" | "required_parameter")
                    && parameter.child_by_field_name("value").is_none(),
                "Unsupported parameter"
            );
            let id = field(parameter, "pattern").or_else(|_| field(parameter, "name"))?;
            ensure!(id.kind() == "identifier", "Expected a simple name");
            *name = &source[id.byte_range()];
            let ty = source[field(parameter, "type")?.byte_range()]
                .trim_start_matches(':')
                .trim();
            ensure!(kind.is_none_or(|old| old == ty), "Mixed parameter types");
            kind = Some(ty);
        }
        ensure!(names[0] != names[1], "Duplicate argument");
        let numbers = match (rust, kind) {
            (true, Some("u32")) => Numbers::U32,
            (true, Some("usize")) if usize::BITS == 64 => Numbers::Usize,
            (false, Some("number")) if !names.contains(&"Math") => Numbers::Js,
            _ => bail!("Expected u32, 64-bit usize or TypeScript number"),
        };
        if rust {
            ensure!(
                Some(&source[field(node, "return_type")?.byte_range()]) == kind,
                "Return type must match parameters"
            );
        }
        let body = Expr::lower(field(node, "body")?, source, &names, rust, 0)?;
        Ok(Self { numbers, body })
    }

    pub fn eval(&self, a: u32, b: u32) -> Result<f64> {
        self.body.eval([a.into(), b.into()], self.numbers)
    }
}

impl<'a> Expr<'a> {
    fn lower(
        node: Node<'a>,
        s: &'a str,
        names: &[&str; 2],
        rust: bool,
        depth: u32,
    ) -> Result<Self> {
        ensure!(depth < 48, "Expression too deep");
        let lower = |n| Self::lower(n, s, names, rust, depth + 1);
        let boxed = |n| lower(n).map(Box::new);
        let text = &s[node.byte_range()];
        match node.kind() {
            "statement_block" => {
                let only = single(node)?;
                ensure!(
                    only.kind() == "return_statement",
                    "Expected a single return"
                );
                lower(only)
            }
            "expression_statement" if rust && !text.trim_end().ends_with(';') => {
                lower(single(node)?)
            }
            "block" | "else_clause" | "return_statement" | "parenthesized_expression" => {
                lower(single(node)?)
            }
            "identifier" => Ok(Self::Arg(
                names
                    .iter()
                    .position(|name| *name == text)
                    .ok_or_else(|| anyhow::anyhow!("Non-argument identifier"))?,
            )),
            "integer_literal" | "number" => {
                Ok(Self::Const(text.replace('_', "").parse::<u32>()?.into()))
            }
            "binary_expression" => {
                let op = &s[field(node, "operator")?.byte_range()];
                ensure!(
                    matches!(
                        op,
                        "+" | "-"
                            | "*"
                            | "/"
                            | "%"
                            | "<"
                            | ">"
                            | "<="
                            | ">="
                            | "=="
                            | "==="
                            | "!="
                            | "!=="
                    ),
                    "Unsupported operator {op}"
                );
                Ok(Self::Binary(
                    op,
                    boxed(field(node, "left")?)?,
                    boxed(field(node, "right")?)?,
                ))
            }
            "if_expression" | "ternary_expression" => Ok(Self::Select(
                boxed(field(node, "condition")?)?,
                boxed(field(node, "consequence")?)?,
                boxed(field(node, "alternative")?)?,
            )),
            "call_expression" if !rust => {
                let name = &s[field(node, "function")?.byte_range()];
                ensure!(
                    matches!(name, "Math.floor" | "Math.ceil" | "Math.round"),
                    "Unsupported call"
                );
                Ok(Self::Math(name, boxed(single(field(node, "arguments")?)?)?))
            }
            other => bail!("Unsupported syntax: {other}"),
        }
    }

    fn eval(&self, args: [f64; 2], mode: Numbers) -> Result<f64> {
        let get = |expr: &Self| expr.eval(args, mode);
        let value = match self {
            Self::Arg(i) => args[*i],
            Self::Const(n) => *n,
            Self::Binary(op, left, right) => {
                let a = get(left)?;
                let b = get(right)?;
                let js = matches!(mode, Numbers::Js);
                match *op {
                    "+" => a + b,
                    "-" => a - b,
                    "*" => a * b,
                    "/" if js => a / b,
                    "/" if b != 0.0 => ((a as u64) / (b as u64)) as f64,
                    "%" => a % b,
                    _ => bail!("Expected a numeric expression"),
                }
            }
            Self::Select(predicate, yes, no) => {
                let Self::Binary(op, left, right) = predicate.as_ref() else {
                    bail!("Expected a comparison")
                };
                let a = get(left)?;
                let b = get(right)?;
                let take = match *op {
                    "<" => a < b,
                    ">" => a > b,
                    "<=" => a <= b,
                    ">=" => a >= b,
                    "==" | "===" => a == b,
                    "!=" | "!==" => a != b,
                    _ => bail!("Expected a comparison"),
                };
                get(if take { yes } else { no })?
            }
            Self::Math(name, inner) => {
                let x = get(inner)?;
                match *name {
                    "Math.floor" => x.floor(),
                    "Math.ceil" => x.ceil(),
                    _ => x.floor() + f64::from(x - x.floor() >= 0.5),
                }
            }
        };
        mode.checked(value)
    }
}
