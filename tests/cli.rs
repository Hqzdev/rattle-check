mod support;
use serde_json::Value;
use std::{
    error::Error,
    fs,
    io::Write,
    process::{Command, Stdio},
};
use support::{cli, json};

type Test = Result<(), Box<dyn Error>>;

#[test]
fn verify_requires_positive_evidence() {
    assert!(cli(&["verify", "examples/limit.rs"]).status.success());
    for file in ["examples/pages.ts", "examples/ring.rs", "src/doctor.rs"] {
        assert_eq!(cli(&["verify", file]).status.code(), Some(1));
    }
    let result = json(&["scan", "examples"]);
    assert_eq!(result["mismatches"], 2);
    assert_eq!(result["matched"], 2);
    assert_eq!(result["results"][1]["differences"], 79);
    assert_eq!(result["results"][2]["differences"], 16);
    assert_eq!(
        result["results"][1]["witness"]["inputs"],
        serde_json::json!([0, 1])
    );
    let scout = json(&["scout", "examples"]);
    assert!(scout["results"][0].get("cases").is_none());
    let map = json(&["map", "examples/ring.rs"]);
    assert_eq!(map["coverage"]["examples/ring.rs"]["matched"], 1);
}

#[test]
fn explicit_hunt_and_changed_rule() -> Test {
    let tmp = tempfile::tempdir()?;
    let file = tmp.path().join("input.ts");
    let name = file.to_str().ok_or("Bad path")?;
    let code = "export const higher = (a: number, b: number) => a > b ? a : b;";
    fs::write(&file, code)?;
    let args = [
        "hunt",
        name,
        "--function",
        "higher",
        "--rule",
        "max",
        "--bound",
        "8",
    ];
    let report = json(&args);
    assert_eq!(report["results"][0]["cases"], 81);
    assert_eq!(report["matched"], 1);
    assert_eq!(fs::read_to_string(&file)?, code);
    let old = tmp.path().join("old.ts");
    fs::write(&old, format!("// rattle-check: max 5 5\n{code}"))?;
    let diff = json(&["diff", old.to_str().ok_or("Bad path")?, name]);
    assert_eq!(diff["declaration_changes"][0]["kind"], "removed");
    Ok(())
}

#[test]
fn never_run_target_and_never_ignore_an_invalid_rule() -> Test {
    let tmp = tempfile::tempdir()?;
    let file = tmp.path().join("fixture.ts");
    let name = file.to_str().ok_or("Bad path")?;
    for code in [
        "// rattle-check: min 4 4\nfunction f(a:number,b:number){return untrusted(a,b)}",
        "// rattle-check: bad 1 1\nfunction f(a:number,b:number){return a}",
        "// rattle-check: pages 0 0\nfunction f(a:number,b:number){return a}",
        "// rattle-check: min 2 2\nconst bad = 3",
        "// rattle-check: min 2 2\nfunction f(",
        "// rattle-check: min 2 2\nasync function f(a:number,b:number){return a<b?a:b}",
        "// rattle-check: min 2 2\nconst f=async(a:number,b:number)=>a<b?a:b",
        "// rattle-check: min 2 2\nconst f=(a:number,b:number)=>a<b?a:b, g=(a:number,b:number)=>a<b?a:b",
    ] {
        fs::write(
            &file,
            format!(
                "// rattle-check: min 2 2\nfunction good(a:number,b:number){{ return a < b ? a : b }}\n{code}"
            ),
        )?;
        assert_eq!(cli(&["verify", name]).status.code(), Some(1), "{code}");
    }
    Ok(())
}

#[test]
fn rounded_percent_agrees_on_small_domain() -> Test {
    let tmp = tempfile::tempdir()?;
    let file = tmp.path().join("percent.ts");
    fs::write(
        &file,
        "// rattle-check: percent 16 16\nfunction percent(a:number,b:number){return Math.round(100*a/b)}",
    )?;
    let data = json(&["hunt", file.to_str().ok_or("Bad path")?]);
    assert_eq!(data["results"][0]["cases"], 152);
    assert_eq!(data["results"][0]["differences"], 0);
    Ok(())
}

#[test]
fn bounded_cheese() {
    let result = json(&["cheese"]);
    assert_eq!(result["cases"], 216);
    assert_eq!(result["stock_limit_errors"], 90);
    assert_eq!(result["exact_delivery_errors"], 0);
}

#[test]
fn mcp_stdio() -> Test {
    let mut child = Command::new(env!("CARGO_BIN_EXE_rattle-check"))
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut stdin = child.stdin.take().ok_or("Missing stdin")?;
    for request in [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#,
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"scan","arguments":{"path":"examples"}}}"#,
        r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"scan","arguments":{"path":"../outside"}}}"#,
        r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"benchmark"}}"#,
    ] {
        writeln!(stdin, "{request}")?;
    }
    drop(stdin);
    let out = child.wait_with_output()?;
    assert!(out.status.success());
    let rows = String::from_utf8(out.stdout)?
        .lines()
        .map(serde_json::from_str)
        .collect::<Result<Vec<Value>, _>>()?;
    assert_eq!(rows.len(), 5);
    assert_eq!(rows[0]["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(rows[1]["result"]["tools"].as_array().map(Vec::len), Some(3));
    assert_eq!(rows[2]["result"]["isError"], false);
    assert_eq!(rows[3]["result"]["isError"], true);
    assert_eq!(rows[4]["result"]["isError"], true);
    Ok(())
}

#[test]
fn ignore_rule_text_in_literals_and_reject_async_rust() -> Test {
    let tmp = tempfile::tempdir()?;
    let source = tmp.path().join("input.rs");
    let path = source.to_str().ok_or("Bad path")?;
    let body = "fn take(a:u32,b:u32)->u32 {if a<b {a} else {b}}";
    let prefix =
        "const NOTE: &str = r\"\n// rattle-check: invalid\n\";\n// rattle-check: min 4 4\n";
    fs::write(&source, format!("{prefix}{body}"))?;
    assert!(cli(&["verify", path]).status.success());
    fs::write(&source, format!("{prefix}async {body}"))?;
    assert_eq!(cli(&["verify", path]).status.code(), Some(1));
    Ok(())
}
