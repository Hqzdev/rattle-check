# Inspect the environment first

```text
$rattle-playground Report local prerequisites. Do not install, download or compile anything.
```

Compare the answer with `rattle-check doctor --json`. A successful probe can report a missing compiler. An unknown CPU flag is not a positive result.

If you already have a trusted, prepared upstream checkout on a compatible machine, see the [lab procedure](../../skills/rattle-playground/references/lab.md). The helper runs the upstream cat target on one input. Check the build settings before drawing conclusions about proof status.

[Toolchain limits](../../docs/rattle.md) · [All exercises](../README.md)
