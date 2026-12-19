# Installation and removal

## Project install

With Node.js, npm and Git available, run this in the target project. The [skills CLI](https://github.com/vercel-labs/skills) downloads the packages. Review the source first if the project already contains skills with the same names.

```sh
npx skills add Hqzdev/rattle-check -a codex claude-code -s '*' -p -y
```

The tested CLI version was 1.11.0. It wrote the project lockfile and installed the skills in `.agents/skills` with Claude Code links in `.claude/skills`. Use `--copy` if your environment cannot use symlinks. Start a fresh client session and run the [first review](../README.md#quick-start).

## One client or one command

```sh
npx skills add Hqzdev/rattle-check -a claude-code -s proof-reviewer -p -y
npx skills add Hqzdev/rattle-check -a codex -s invariant-hunter -p -y
```

For personal use across projects, substitute `-g` for `-p`. Avoid duplicate installations in the same client. Use `npx skills list` to inspect names and destinations and `npx skills remove` to select the packages to remove. Keep unrelated skills.

## Local checkout

```sh
git clone https://github.com/Hqzdev/rattle-check.git
cd rattle-check
cargo install --path . --locked
rattle-check install both .
```

Use stable Rust (tested on 1.96) and a C compiler to build the Tree-sitter parsers. Once built, the binary includes all nine skill directories. Neither Python nor Node is needed for this route. You can also install just the executable from GitHub with `cargo install --git https://github.com/Hqzdev/rattle-check.git --locked rattle-check`.

Choose an existing project directory instead of the dot to install elsewhere. Replace `both` with `codex` or `claude` for one client. Append skill names to select individual commands. To remove unchanged copies run `rattle-check install both . --remove` with the same version, scope and selection. Keep unrelated packages and local edits. Use the skills CLI for packages it installed.

## Upgrading from rattle-skills

The project name changed. The nine command names stayed the same. Working installations do not need a second copy. When updating, remove the previous packages using the original installation method and scope, then reinstall from the new address. Inspect the project lockfile before committing it.

For a repository clone, check the URL with `git remote -v` and update the matching remote with `git remote set-url origin https://github.com/Hqzdev/rattle-check.git`.

[Diagnostics](troubleshooting.md) · [Command guide](guide.md)
