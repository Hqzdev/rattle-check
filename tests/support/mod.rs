use serde_json::Value;
use std::process::{Command, Output};

pub fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rattle-check"))
        .args(args)
        .output()
        .unwrap_or_else(|err| panic!("CLI failed: {err}"))
}

pub fn json(args: &[&str]) -> Value {
    let mut items = vec!["--json"];
    items.extend_from_slice(args);
    let out = cli(&items);
    assert!(
        out.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap_or_else(|err| panic!("Expected JSON: {err}"))
}
