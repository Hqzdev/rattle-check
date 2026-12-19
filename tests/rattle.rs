//! Smoke test only. Extract the Rust-compatible executable subset, never
//! treating this as a Rattle build or a check of AnTT clauses.
mod support;
use std::{error::Error, fs, process::Command};

#[test]
fn cross_check_arithmetic_and_protocol() -> Result<(), Box<dyn Error>> {
    let project = tempfile::tempdir()?;
    for name in ["bounds", "main"] {
        let text = fs::read_to_string(format!("rattle/src/{name}.rt"))?;
        let runtime = text
            .lines()
            .filter(|line| {
                let trim = line.trim_start();
                !["#![dialect(", "#[total]", "ensures {", "requires {"]
                    .iter()
                    .any(|prefix| trim.starts_with(prefix))
            })
            .collect::<Vec<_>>()
            .join("\n");
        fs::write(project.path().join(format!("{name}.rs")), runtime)?;
    }
    let binary = project.path().join("vectors");
    let status = Command::new("rustc")
        .current_dir(project.path())
        .args(["--edition=2024", "main.rs", "-o"])
        .arg(&binary)
        .status()?;
    assert!(status.success());
    let result = support::json(&["cross-check", binary.to_str().ok_or("Bad path")?]);
    assert_eq!(result["matching_rows"], 1056);
    assert_eq!(result["proof_checked"], false);
    Ok(())
}
