use anyhow::{Result, ensure};
use serde_json::{Value, json};
use std::{
    env,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

fn executable(path: &Path) -> bool {
    let Ok(metadata) = path.metadata() else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if metadata.permissions().mode() & 0o111 == 0 {
            return false;
        }
    }
    metadata.is_file()
}

fn find(name: &str) -> Option<PathBuf> {
    env::split_paths(&env::var_os("PATH")?)
        .map(|dir| dir.join(name))
        .find(|p| executable(p))?
        .canonicalize()
        .ok()
}

pub fn inspect(checkout: Option<&Path>) -> Result<Value> {
    let root = checkout.unwrap_or(Path::new(".")).canonicalize()?;
    let built = root.join("build/rattle");
    let compiler = if executable(&built) {
        Some(built)
    } else {
        find("rattle")
    };
    let linux = cfg!(all(target_arch = "x86_64", target_os = "linux"));
    #[cfg(target_arch = "x86_64")]
    let avx2 = Some(std::is_x86_feature_detected!("avx2"));
    #[cfg(not(target_arch = "x86_64"))]
    let avx2: Option<bool> = None;
    let bazel = find("bazel");
    let gcc = find("gcc");
    let ready =
        linux && avx2 == Some(true) && compiler.is_some() && bazel.is_some() && gcc.is_some();
    Ok(
        json!({"os":env::consts::OS,"arch":env::consts::ARCH,"linux_x86_64":linux,
        "avx2":avx2,"compiler":compiler,"bazel":bazel,"gcc":gcc,"prerequisites_present":ready}),
    )
}

pub fn lab(root: &Path) -> Result<Value> {
    let root = root.canonicalize()?;
    ensure!(
        root.join("tests/programs/cat").is_dir(),
        "Expected tests/programs/cat under the trusted checkout"
    );
    let state = inspect(Some(&root))?;
    ensure!(
        state["prerequisites_present"] == true,
        "Not run. Missing prerequisites: {state}"
    );
    let path = state["bazel"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("No Bazel path"))?;
    let mut child = Command::new(path)
        .current_dir(root)
        .args(["run", "//tests/programs/cat"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let input = b"hello\n";
    let sent = child
        .stdin
        .take()
        .ok_or_else(|| anyhow::anyhow!("No stdin"))?
        .write_all(input);
    let output = child.wait_with_output()?;
    sent?;
    ensure!(
        output.status.success() && output.stdout == input,
        "Round trip failed: {}",
        output.status
    );
    Ok(json!({"target":"//tests/programs/cat","round_trip":true,"proof_checked":false}))
}
