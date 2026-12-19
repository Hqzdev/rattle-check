# Reproduce the checks

Use stable Rust and a C toolchain. The paired command controls assume Unix. From the repository root run the following.

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo run --locked --example corpus > observed.json
diff -u docs/measurements.json observed.json
cargo run --locked -- cheese
```

A clean diff means the Rust replays reproduce the four original counts. The cheese experiment is separate. [CLI tests](../tests/cli.rs) exercise Tree-sitter analysis on the actual TypeScript input and Rust fixtures. [Arithmetic smoke tests](../tests/rattle.rs) compile only the common syntax with rustc. See [native Rattle setup](../rattle/README.md) for the independent build.

## Client behavior

1. Open a fresh project with one test input and a project-scoped installation. Confirm the selected command is visible.
2. Run the explicit prompt from [the exercises](../demo/README.md). Inspect the answer and tool events separately.
3. In a fresh session ask a related question without naming any command. Record actual instruction reads. Do not infer activation solely from the answer's style.
4. Ask Scout for advice on a good teaching candidate. Confirm it stops at advice. Then request a draft with review excluded. Check for any excluded work and source changes.
5. Compare against a separate directory with identical inputs and no project skills. Keep model, permissions, user instructions and trial count matched. Save only sanitized results.

Use [the reporting template](../.github/ISSUE_TEMPLATE/client-trial.md) for new observations.
