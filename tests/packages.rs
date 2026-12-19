mod support;
use regex::Regex;
use std::{error::Error, fs, path::Path};
use support::{cli, json};
type Test = Result<(), Box<dyn Error>>;

fn documents(root: &Path) -> std::io::Result<Vec<std::path::PathBuf>> {
    let mut docs = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            docs.extend(documents(&path)?);
        } else if path.extension().is_some_and(|ext| ext == "md") {
            docs.push(path);
        }
    }
    Ok(docs)
}

#[test]
fn profiles_and_resources() -> Test {
    let tmp = tempfile::tempdir()?;
    let project = tmp.path().to_str().ok_or("Bad path")?;
    let out = json(&["install", "both", project]);
    assert_eq!(out["paths"].as_array().map(Vec::len), Some(18));
    let links = Regex::new(r"\]\(([^)]+)\)")?;
    for skill in fs::read_dir("skills")? {
        let source = skill?.path();
        let name = source.file_name().ok_or("No name")?;
        let codex = tmp.path().join(".agents/skills").join(name);
        let claude = tmp.path().join(".claude/skills").join(name);
        let meta: serde_yaml::Value =
            serde_yaml::from_str(&fs::read_to_string(codex.join("agents/openai.yaml"))?)?;
        assert_eq!(
            meta["policy"]["allow_implicit_invocation"].as_bool(),
            Some(false)
        );
        assert!(!claude.join("agents").exists());
        let text = fs::read_to_string(claude.join("SKILL.md"))?;
        assert_eq!(text, fs::read_to_string(source.join("SKILL.md"))?);
        let header: serde_yaml::Value =
            serde_yaml::from_str(text.split("---").nth(1).ok_or("Missing header")?)?;
        assert_eq!(header["disable-model-invocation"].as_bool(), Some(true));
        assert_eq!(header["name"].as_str(), name.to_str());
        assert_eq!(
            text.replacen("disable-model-invocation: true\n", "", 1),
            fs::read_to_string(codex.join("SKILL.md"))?
        );
        for folder in [codex, claude] {
            for file in documents(&folder)? {
                for link in links.captures_iter(&fs::read_to_string(&file)?) {
                    if link[1].starts_with("https://") {
                        continue;
                    }
                    let dest = file
                        .parent()
                        .ok_or("No parent")?
                        .join(&link[1])
                        .canonicalize()?;
                    assert!(dest.starts_with(folder.canonicalize()?) && dest.is_file());
                }
            }
        }
        if source.join("references").is_dir() {
            for entry in fs::read_dir(source.join("references"))? {
                let entry = entry?;
                let shared = Path::new("references").join(entry.file_name());
                if shared.exists() {
                    assert_eq!(fs::read(shared)?, fs::read(entry.path())?);
                }
            }
        }
    }
    assert!(
        cli(&["install", "both", project, "--remove"])
            .status
            .success()
    );
    assert_eq!(fs::read_dir(tmp.path().join(".agents/skills"))?.count(), 0);
    Ok(())
}

#[test]
fn refuse_modified_or_unknown_packages() -> Test {
    let tmp = tempfile::tempdir()?;
    let path = tmp.path().to_str().ok_or("Bad path")?;
    assert!(
        !cli(&["install", "both", path, "../invalid"])
            .status
            .success()
    );
    assert!(!tmp.path().join(".agents").exists());
    let args = ["install", "both", path, "rattle-scout"];
    assert!(cli(&args).status.success());
    assert!(!cli(&args).status.success());
    let marker = tmp.path().join(".claude/skills/rattle-scout/local");
    fs::write(&marker, "keep")?;
    assert!(
        !cli(&["install", "both", path, "rattle-scout", "--remove"])
            .status
            .success()
    );
    assert!(tmp.path().join(".agents/skills/rattle-scout").exists());
    assert_eq!(fs::read_to_string(marker)?, "keep");
    Ok(())
}

#[cfg(unix)]
#[test]
fn refuse_linked_target() -> Test {
    let tmp = tempfile::tempdir()?;
    let outside = tempfile::tempdir()?;
    std::os::unix::fs::symlink(outside.path(), tmp.path().join(".claude"))?;
    assert!(
        !cli(&["install", "both", tmp.path().to_str().ok_or("Bad path")?])
            .status
            .success()
    );
    assert_eq!(fs::read_dir(outside.path())?.count(), 0);
    assert!(!tmp.path().join(".agents").exists());
    Ok(())
}

#[test]
fn lab_requires_trusted_target() -> Test {
    let tmp = tempfile::tempdir()?;
    let path = tmp.path().to_str().ok_or("Bad path")?;
    assert!(
        !cli(&["playground", "--trusted-checkout", path])
            .status
            .success()
    );
    assert!(json(&["doctor", path])["linux_x86_64"].is_boolean());
    Ok(())
}

#[cfg(unix)]
#[test]
fn reject_output_mismatch() {
    let same = json(&["benchmark", "/bin/cat", "/bin/cat", "examples/clauses.md"]);
    assert_eq!(same["pairs"].as_array().map(Vec::len), Some(20));
    let bad = cli(&[
        "benchmark",
        "/bin/cat",
        "/usr/bin/true",
        "examples/clauses.md",
    ]);
    assert!(!bad.status.success());
    assert!(String::from_utf8_lossy(&bad.stderr).contains("Output mismatch"));
}

#[test]
fn documentation() -> Test {
    let links = Regex::new(r##"(?:\]\(|(?:src|href)=")([^)"#]+)"##)?;
    let mut files = Vec::new();
    for folder in [
        "docs",
        "demo",
        "examples",
        ".github",
        "skills",
        "references",
        "rattle",
    ] {
        files.extend(documents(Path::new(folder))?);
    }
    for file in fs::read_dir(".")? {
        let path = file?.path();
        if path.extension().is_some_and(|e| e == "md") {
            files.push(path);
        }
    }
    for page in files {
        for captures in links.captures_iter(&fs::read_to_string(&page)?) {
            if captures[1].starts_with("https://") {
                continue;
            }
            let target = page.parent().ok_or("Parent")?.join(&captures[1]);
            assert!(
                target.exists(),
                "{} -> {}",
                page.display(),
                target.display()
            );
        }
    }
    let readme = fs::read_to_string("README.md")?;
    for dir in fs::read_dir("skills")? {
        let name = dir?.file_name().to_string_lossy().into_owned();
        let start = format!("[{name}](demo/");
        let demo = readme
            .split_once(&start)
            .ok_or(&*name)?
            .1
            .split_once(')')
            .ok_or("path")?
            .0;
        assert!(fs::read_to_string(Path::new("demo").join(demo))?.contains(&format!("${name}")));
    }
    Ok(())
}
