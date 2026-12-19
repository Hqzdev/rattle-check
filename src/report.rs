use anyhow::Result;
use serde_json::Value;

pub fn print(value: Value, json: bool) -> Result<()> {
    if json || value.get("results").is_none() {
        println!("{}", serde_json::to_string_pretty(&value)?);
        return Ok(());
    }
    println!(
        "{} files · {} functions · {} matched · {} mismatched · {} incomplete",
        value["files"],
        value["functions"],
        value["matched"],
        value["mismatches"],
        value["incomplete"]
    );
    for row in value["results"].as_array().into_iter().flatten() {
        let text = |key: &str| row[key].as_str().unwrap_or_default();
        println!(
            "{}:{}  {}  {}",
            text("file"),
            row["line"],
            text("name"),
            text("status")
        );
        if let Some(rule) = row["check"]["rule"].as_str() {
            println!(
                "  rule: {rule}  domain: 0..={} × 0..={}",
                row["check"]["max_a"], row["check"]["max_b"]
            );
        }
        if !row["cases"].is_null() {
            println!(
                "  {} differences in {} cases",
                row["differences"], row["cases"]
            );
        }
        if let Some(witness) = row.get("witness").filter(|v| !v.is_null()) {
            println!(
                "  inputs {}  expected {}  observed {}",
                witness["inputs"], witness["expected"], witness["observed"]
            );
        }
        if let Some(reason) = row["reason"].as_str() {
            println!("  {reason}");
        }
    }
    for issue in value["issues"].as_array().into_iter().flatten() {
        eprintln!("Skipped: {issue}");
    }
    if value["matched"] == 0 && value["mismatches"] == 0 {
        println!(
            "No completed finite checks. Use scout for candidates or hunt with --function and --rule."
        );
    } else {
        println!("Bounded model checks only. No proof or source execution.");
    }
    Ok(())
}
