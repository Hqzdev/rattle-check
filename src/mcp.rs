//! A read-only, line-delimited MCP transport. Tools are restricted to the launch directory.
use crate::analysis::{self, Mode};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{
    io::{self, BufRead, Write},
    path::{Component, Path},
};

fn tools() -> Value {
    let available = [
        (
            "scan",
            "Inventory source and evaluate explicit finite rules",
        ),
        (
            "scout",
            "List Rust and TypeScript functions without checking rules",
        ),
        ("map", "Group evidence by source file"),
    ];
    json!({"tools":available.map(|(name,description)|json!({
        "name":name,"description":description,
        "inputSchema":{"type":"object","properties":{"path":{"type":"string"}},"additionalProperties":false},
        "annotations":{"readOnlyHint":true,"openWorldHint":false}
    }))})
}

fn call(params: &Value) -> Result<Value> {
    let mode = match params["name"].as_str() {
        Some("scan") => Mode::Scan,
        Some("scout") => Mode::Scout,
        Some("map") => Mode::Map,
        _ => bail!("Unknown tool"),
    };
    let path = match params.pointer("/arguments/path") {
        None => Path::new("."),
        Some(arg) => Path::new(arg.as_str().context("Expected a path string")?),
    };
    ensure!(
        !path.is_absolute()
            && path
                .components()
                .all(|c| matches!(c, Component::Normal(_) | Component::CurDir)),
        "Use a relative path inside the workspace"
    );
    let cwd = std::env::current_dir()?.canonicalize()?;
    ensure!(path.canonicalize()?.starts_with(&cwd), "Outside workspace");
    analysis::run(path, mode)
}

fn response(msg: Value) -> Option<Value> {
    let id = msg.get("id")?;
    let result = match msg["method"].as_str() {
        Some("initialize") => {
            json!({"protocolVersion":"2025-06-18","capabilities":{"tools":{"listChanged":false}},
            "serverInfo":{"name":"rattle-check","version":env!("CARGO_PKG_VERSION")}})
        }
        Some("ping") => json!({}),
        Some("tools/list") => tools(),
        Some("tools/call") => {
            let (failed, text) = match call(&msg["params"]) {
                Ok(result) => (false, result.to_string()),
                Err(e) => (true, e.to_string()),
            };
            json!({"isError":failed,"content":[{"type":"text","text":text}]})
        }
        _ => {
            return Some(
                json!({"jsonrpc":"2.0","id":id,"error":{"code":-32601,"message":"Method not found"}}),
            );
        }
    };
    Some(json!({"jsonrpc":"2.0","id":id,"result":result}))
}

pub fn serve() -> Result<()> {
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let reply = match serde_json::from_str(&line?) {
            Ok(msg) => response(msg),
            Err(_) => Some(
                json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Parse error"}}),
            ),
        };
        if let Some(value) = reply {
            writeln!(out, "{value}")?;
            out.flush()?;
        }
    }
    Ok(())
}
