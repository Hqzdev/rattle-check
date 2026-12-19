# The disappearing endpoint

```text
$invariant-hunter Review merge with fixed=false in examples/intervals.rs. The set of covered integers must stay unchanged. Find a small reachable failure and a passing control.
```

Use nested intervals. The input [0, 2] followed by [1, 1] covers 0, 1 and 2. A faulty update shrinks the right endpoint to 1. The control keeps the greater endpoint.

```sh
cargo run --locked --example corpus
```

Coverage alone does not require a minimal number of intervals. Ask for that property separately if your application needs it. Never run an unfamiliar repository just to reproduce an example.

[See the finite search](../../examples/corpus.rs) · [All exercises](../README.md)
