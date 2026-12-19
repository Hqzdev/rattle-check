# Measuring a pair of programs

Choose two trusted binaries that implement the same deterministic stdin/stdout task. Use the same native host and byte-for-byte identical input. Match error handling and side effects. Check both outputs against an independent reference before comparing their times.

## Run

```sh
python3 skills/rattle-benchmark/scripts/paired.py ./rust-program ./rattle-program data.bin
```

The [runner](../skills/rattle-benchmark/scripts/paired.py) takes one reference output, runs four warm-up pairs, then records twenty pairs in alternating order. A nonzero exit, timeout or stdout disagreement interrupts the run.

Each sample covers process startup, input, execution and output collection. The summary reports milliseconds, the median and the difference between inclusive upper and lower quartiles. For a tiny program the operating system can dominate this measurement.

## Report

Keep input size and provenance, CPU, OS, toolchain versions, build flags, verification status and raw pairs. Report the dispersion alongside a median. Never infer functional correctness or proof strength from a faster time.

The [harness exercise](../demo/benchmark/README.md) works without Rattle. The repository contains no measured Rust versus Rattle speedup.
