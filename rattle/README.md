# Native Rattle kernel

The [entry point](src/main.rt) emits a deterministic stream of 1,056 rows. [Bounds](src/bounds.rt) has totality and functional contracts for minimum, maximum and cursor wraparound. The [AnTT proof configuration](proofs/Lib.antt) requests the default tactic. The page and percentage routines use independent formulas on a bounded input grid. They have no functional postconditions.

**Native status:** the compiler and checker have not run on these sources. The proof configuration may leave open goals. No checked theorem or benchmark is claimed.

## Build on a compatible host

Use native x86-64 Linux with AVX2. Prepare a trusted [upstream checkout](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle) and complete its compiler bootstrap first. The Bazel override expects a link named upstream to the inner rattle directory. From the Rattle Check root, with the Rust CLI installed, run the following once.

```sh
cd rattle
ln -s /absolute/path/to/anthropics/rattle/rattle upstream
bazel build //:check_vectors
rattle-check cross-check ./bazel-bin/check_vectors
```

Keep the build output and examine reported assumptions. A checker failure and an output mismatch are separate outcomes. Only run a trusted binary. The comparison rejects truncated, malformed, reordered or extra rows.

## Protocol

For each a from 0 to 32, then b from 1 to 32, print seven whitespace-separated unsigned integers per line. They are a, b, minimum, maximum, pages, advance and percent. The sentinel 4294967295 marks an invalid cursor or a score above the total. The Rust comparison computes [its own expected rows](../src/lib.rs).

## Compare both executables

From the repository root after a successful native build, compile the [Rust counterpart](../examples/vectors.rs). Both programs produce their own fixed input grid and take empty stdin.

```sh
cargo build --locked --release --example vectors
rattle-check cross-check rattle/bazel-bin/check_vectors
rattle-check benchmark target/release/examples/vectors rattle/bazel-bin/check_vectors /dev/null
```

The benchmark also checks byte-for-byte agreement on each run. It includes process startup and formatting all 1,056 lines. See [measurement limits](../docs/benchmarking.md).

## Portable test

`cargo test --test rattle` extracts the arithmetic bodies, removes Rattle-specific attributes and clauses in a temporary directory and compiles the shared syntax with rustc. This exercises the wire format and arithmetic only. It does not test Rattle syntax, its compiler, the generated proof obligations or their acceptance.
