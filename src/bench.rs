use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{
    io::{Read, Seek, Write},
    path::Path,
    process::{Command, Stdio},
    time::{Duration, Instant},
};
use wait_timeout::ChildExt;

pub fn execute(path: &Path, data: &[u8]) -> Result<(Vec<u8>, f64)> {
    let mut input = tempfile::tempfile()?;
    input.write_all(data)?;
    input.rewind()?;
    let mut output = tempfile::tempfile()?;
    let start = Instant::now();
    let mut child = Command::new(path)
        .stdin(input)
        .stdout(output.try_clone()?)
        .stderr(Stdio::inherit())
        .spawn()
        .with_context(|| format!("Launching {}", path.display()))?;
    let Some(status) = child.wait_timeout(Duration::from_secs(30))? else {
        let _ = child.kill();
        child.wait()?;
        bail!("Process exceeded 30 seconds: {}", path.display());
    };
    let elapsed = start.elapsed().as_secs_f64() * 1000.0;
    ensure!(status.success(), "{} returned {status}", path.display());
    ensure!(
        output.metadata()?.len() <= 64 * 1024 * 1024,
        "Output exceeds 64 MiB"
    );
    output.rewind()?;
    let mut bytes = Vec::new();
    output.read_to_end(&mut bytes)?;
    Ok((bytes, elapsed))
}

fn summary(mut times: [f64; 20]) -> Value {
    times.sort_by(f64::total_cmp);
    let quartile = |q: usize| {
        let pos = 19 * q;
        let frac = (pos % 4) as f64 / 4.0;
        times[pos / 4] * (1.0 - frac) + times[pos / 4 + 1] * frac
    };
    json!({"median":quartile(2),"iqr":quartile(3)-quartile(1)})
}

pub fn compare(first: &Path, second: &Path, input: &Path) -> Result<Value> {
    let paths = [first.canonicalize()?, second.canonicalize()?];
    let data = std::fs::read(input)?;
    let (reference, _) = execute(&paths[0], &data)?;
    let mut times = [[0.0; 20]; 2];
    let mut pairs = Vec::new();
    for round in 0..24 {
        for id in [round % 2, 1 - round % 2] {
            let (output, elapsed) = execute(&paths[id], &data)?;
            ensure!(
                output == reference,
                "Output mismatch in {} at round {round}",
                paths[id].display()
            );
            if round >= 4 {
                times[id][round - 4] = elapsed;
            }
        }
        if round >= 4 {
            pairs.push(json!({"rust":times[0][round-4],"rattle":times[1][round-4]}));
        }
    }
    Ok(
        json!({"unit":"ms","bytes":data.len(),"warmups":4,"pairs":pairs,
        "summary":{"rust":summary(times[0]),"rattle":summary(times[1])}}),
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn inclusive_quartiles() {
        let values = std::array::from_fn(|i| (19 - i) as f64);
        assert_eq!(
            super::summary(values),
            serde_json::json!({"median":9.5,"iqr":9.5})
        );
    }
}
