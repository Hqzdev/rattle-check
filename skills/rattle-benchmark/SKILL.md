---
disable-model-invocation: true
name: rattle-benchmark
description: "Measure a trusted Rust and Rattle executable pair with identical input after establishing output agreement."
---

# Rattle Benchmark

Use `rattle-check doctor --json` to inspect the local host. If the Rust CLI is missing, link [installation](https://github.com/Hqzdev/rattle-check/blob/main/docs/install.md) and state that execution is pending. Never install software automatically. Require native Linux x86-64 with AVX2 for publishable Rattle timings. Check for emulation, flags, versions, CPU and load. Stop after diagnostics for a readiness request.

Select two trusted deterministic programs that read stdin. Confirm required side effects and agree on an independent reference for the corpus. For a requested run use `rattle-check benchmark RUST_BINARY RATTLE_BINARY INPUT_FILE --json`. Stop on output differences, nonzero exits or timeouts. Preserve raw pairs, byte size, ordering, median and interquartile range. Include startup and I/O in the interpretation. Avoid extrapolating to inner-loop performance or correctness.

Do not invoke other skills or repeat on later turns without a request. Respect exclusions and keep the project unchanged.
