# Rust command reference

Install with `cargo install --path . --locked` from the checkout. For development, substitute `cargo run --locked --` for `rattle-check`. All commands except the MCP server accept `--json`.

## Find a counterexample

```sh
rattle-check scan examples
rattle-check scout src
rattle-check hunt examples/pages.ts --function pages --rule pages --bound 12
rattle-check verify examples/limit.rs
rattle-check map examples
rattle-check diff old.rs new.rs
```

Scan walks visible Rust, TypeScript and TSX files using Tree-sitter. It does not run the project or install dependencies. It skips ignored files, hidden directories, symlinks and common build directories. Use a specific file to narrow the scope. A scan can include test fixtures, so scan your source directory when using verify in CI.

Scout inventories named functions. A candidate fits the expression model. A developer still decides whether a port makes sense. Map groups results by file. Diff compares rule names and bounds for uniquely named functions in two source snapshots. It cannot infer semantic equivalence or compare AnTT theorems.

## Declare a rule

Place a line immediately before a function declaration. Supply two inclusive upper bounds from 0 through 255. Evaluation starts at zero and skips inputs outside the rule's domain. For a one-off check use hunt with a function name, a rule and one bound for both arguments. An explicit selection overrides a declaration.

```rust
// rattle-check: min 10 5
pub fn supply(order: u32, stock: u32) -> u32 {
    if order < stock { order } else { stock }
}
```

| Rule | Inputs | Expected output |
| --- | --- | --- |
| min | a, b | Smaller value |
| max | a, b | Larger value |
| pages | records, size > 0 | Count of nonempty pages |
| advance | cursor < capacity | Next slot, wrapping to zero |
| percent | score ≤ maximum, maximum > 0 | Nearest whole percent, halves round up |

Scan and hunt report the first mismatch in lexicographic input order and the total number of mismatches. **Verify** exits 0 only when at least one check ran and all declared checks matched without scan errors. It exits 1 for a mismatch, an incomplete run or no evidence. A command or input error exits 2. Other analysis commands are informational. Unannotated functions are never treated as verified.

## Model boundaries

Use two u32 parameters or two usize parameters on a 64-bit Rust host, or two typed number parameters in TypeScript. Supported expressions include decimal nonnegative integer constants, the two arguments, arithmetic, comparisons in conditional expressions, Rust if/else, TypeScript ternaries, and Math.floor, Math.ceil and Math.round. Keep one expression or return statement per body. The model assumes ordinary unshadowed Math operations and well-typed, synchronous code. It does not resolve external bindings or perform a full type check.

Unsupported syntax, empty domains, non-finite results and unsigned overflow give incomplete results. The model caps integer magnitude at the exact JavaScript integer limit, source size at 2 MiB per file and work at two million candidate pairs per command. Evaluation is a finite model, not execution of the target or an AnTT theorem.

## Other entry points

- `rattle-check cheese` enumerates the [shop exercise](../demo/cheese/README.md).
- `rattle-check install both .` installs the embedded skills. See [removal rules](install.md).
- `rattle-check doctor` reports local prerequisites.
- `rattle-check playground --trusted-checkout PATH` runs the [upstream example](rattle.md).
- `rattle-check cross-check BINARY` checks [native test vectors](../rattle/README.md).
- `rattle-check benchmark RUST RATTLE INPUT` measures [paired programs](benchmarking.md).
- `rattle-check mcp` serves [read-only tools](mcp.md).
