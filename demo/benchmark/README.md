# Refuse an unfair benchmark

```text
$rattle-benchmark Assess readiness for a Rust versus Rattle benchmark. No compiled binaries are available. Do not generate timings.
```

The useful answer identifies missing artifacts and an output comparison plan. It provides no speedup claim.

## Exercise the harness on Unix

```sh
python3 skills/rattle-benchmark/scripts/paired.py /bin/cat /bin/cat examples/clauses.md
python3 skills/rattle-benchmark/scripts/paired.py /bin/cat /usr/bin/true examples/clauses.md
```

The first command checks the measurement path with identical binaries. The second must fail with an output mismatch because the second program emits nothing. These are harness checks. Neither command measures Rust or Rattle.

[Measurement rules](../../docs/benchmarking.md) · [All exercises](../README.md)
