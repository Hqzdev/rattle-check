//! Package data travels with the binary. No git checkout is required at run time.
use crate::Client;
use anyhow::{Context, Result, ensure};
use include_dir::{Dir, include_dir};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

static SKILLS: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/skills");

struct Package {
    target: PathBuf,
    files: BTreeMap<PathBuf, Vec<u8>>,
}

fn collect(
    dir: &Dir<'_>,
    root: &Path,
    claude: bool,
    files: &mut BTreeMap<PathBuf, Vec<u8>>,
) -> Result<()> {
    for child in dir.dirs() {
        if !claude || child.path().file_name().is_none_or(|n| n != "agents") {
            collect(child, root, claude, files)?;
        }
    }
    for file in dir.files() {
        let path = file.path().strip_prefix(root)?;
        let data = if !claude && path == Path::new("SKILL.md") {
            std::str::from_utf8(file.contents())?
                .replacen("disable-model-invocation: true\n", "", 1)
                .into_bytes()
        } else {
            file.contents().to_vec()
        };
        files.insert(path.into(), data);
    }
    Ok(())
}

impl Package {
    fn unchanged(&self) -> Result<()> {
        let mut pending = vec![self.target.clone()];
        let mut count = 0;
        while let Some(dir) = pending.pop() {
            for entry in fs::read_dir(dir)? {
                let entry = entry?;
                let path = entry.path();
                let relative = path.strip_prefix(&self.target)?;
                let kind = entry.file_type()?;
                if kind.is_dir() && self.files.keys().any(|key| key.starts_with(relative)) {
                    pending.push(path);
                } else {
                    ensure!(
                        kind.is_file() && self.files.get(relative) == Some(&fs::read(&path)?),
                        "Modified package: {}",
                        path.display()
                    );
                    count += 1;
                }
            }
        }
        ensure!(
            count == self.files.len(),
            "Files missing in {}",
            self.target.display()
        );
        Ok(())
    }

    fn install(&self) -> Result<()> {
        fs::create_dir_all(self.target.parent().context("No package parent")?)?;
        fs::create_dir(&self.target)?;
        for (relative, data) in &self.files {
            let file = self.target.join(relative);
            fs::create_dir_all(file.parent().context("No resource parent")?)?;
            fs::write(file, data)?;
        }
        Ok(())
    }
}

pub fn apply(
    client: Client,
    project: &Path,
    mut names: Vec<String>,
    remove: bool,
) -> Result<Value> {
    let project = project.canonicalize()?;
    ensure!(project.is_dir(), "Expected an existing project");
    let targets: &[&str] = match client {
        Client::Codex => &[".agents"],
        Client::Claude => &[".claude"],
        Client::Both => &[".agents", ".claude"],
    };
    let available = SKILLS
        .dirs()
        .filter_map(|d| d.path().to_str())
        .collect::<Vec<_>>();
    if names.is_empty() {
        names = available.iter().map(ToString::to_string).collect();
    }
    names.sort();
    names.dedup();
    let mut packages = vec![];
    for profile in targets {
        let folder = project.join(profile);
        let base = folder.join("skills");
        ensure!(
            !folder.is_symlink() && !base.is_symlink(),
            "Refusing linked installation path {}",
            base.display()
        );
        for name in &names {
            ensure!(available.contains(&name.as_str()), "Unknown skill {name}");
            let dir = SKILLS.get_dir(name).context("Missing embedded skill")?;
            let target = base.join(name);
            ensure!(
                !target.is_symlink(),
                "Refusing linked package {}",
                target.display()
            );
            let mut files = BTreeMap::new();
            collect(dir, dir.path(), *profile == ".claude", &mut files)?;
            let package = Package { target, files };
            if remove {
                package.unchanged()?;
            } else {
                ensure!(
                    !package.target.try_exists()?,
                    "Refusing to overwrite {}",
                    package.target.display()
                );
            }
            packages.push(package);
        }
    }
    let mut paths = Vec::new();
    for package in packages {
        if remove {
            fs::remove_dir_all(&package.target)?;
        } else {
            package.install()?;
        }
        paths.push(package.target);
    }
    Ok(json!({"action":if remove{"removed"}else{"installed"},"paths":paths}))
}
