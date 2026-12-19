use anyhow::{Result, ensure};
use rattle_check::{Rule, vectors};
use serde_json::{Value, json};
use std::path::Path;

pub fn cheese() -> Value {
    let (mut weak, mut strong, mut cases) = (0, 0, 0);
    for order in 0..=5 {
        for stock in 0..=5 {
            for given in 0..=5 {
                let expected = Some(given) == Rule::Min.expected(order, stock);
                let allowed = given <= stock;
                let repaired = allowed && given <= order && (given == stock || given == order);
                weak += u32::from(allowed != expected);
                strong += u32::from(repaired != expected);
                cases += 1;
            }
        }
    }
    json!({"cases":cases,"stock_limit_errors":weak,"exact_delivery_errors":strong,
        "witness":{"order":3,"stock":5,"delivered":0,"required":Rule::Min.expected(3,5)}})
}

fn check_rows(output: &[u8]) -> Result<Value> {
    let expected: Vec<_> = vectors().collect();
    let mut lines = std::str::from_utf8(output)?.lines();
    for row in &expected {
        let line = lines
            .next()
            .ok_or_else(|| anyhow::anyhow!("Missing row for {}, {}", row[0], row[1]))?;
        let observed = line
            .split_whitespace()
            .map(str::parse::<u32>)
            .collect::<Result<Vec<_>, _>>()?;
        ensure!(
            observed == row.as_slice(),
            "Expected {row:?}, got {observed:?}"
        );
    }
    ensure!(
        lines.next().is_none(),
        "Extra rows after the last test case"
    );
    Ok(
        json!({"matching_rows":expected.len(),"scope":"finite output comparison","proof_checked":false}),
    )
}

pub fn cross_check(path: &Path) -> Result<Value> {
    let (output, _) = crate::bench::execute(&path.canonicalize()?, &[])?;
    check_rows(&output)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_malformed_streams() {
        let mut text = String::new();
        for row in vectors() {
            text += &row.map(|n| n.to_string()).join(" ");
            text.push('\n');
        }
        assert!(check_rows(text.as_bytes()).is_ok());
        assert!(check_rows(&[]).is_err());
        assert!(check_rows(text.replacen("0 1", "0 2", 1).as_bytes()).is_err());
        assert!(check_rows((text + "0\n").as_bytes()).is_err());
    }
}
