# First local run

Use a disposable copy of a trusted upstream source tree with its toolchain already built. From the rattle subdirectory run the following only when the probe reports the prerequisites present.

```sh
printf 'hello\n' | bazel run //tests/programs/cat
```

Compare stdout with exactly one line containing hello. Capture Bazel diagnostics on stderr separately. Check the target configuration, proof status, exclusions and axioms before describing any verification. The round trip checks only this one input.

For a different trusted example inspect the BUILD file and use its own label. Keep build caches local. Do not substitute a system cat or fall back to --unproved. See [the upstream quick start](https://github.com/anthropics/rattle/blob/main/rattle/README.md).
