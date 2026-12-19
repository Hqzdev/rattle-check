# Running Rattle locally

[Upstream Rattle](https://github.com/anthropics/rattle) is a research preview. Reading a contract and preparing a draft do not require a compiler.

## Readiness

Run `rattle-check doctor --json` from a trusted checkout. Check the OS, architecture, AVX2 flag, compiler, GCC and Bazel. A missing flag on a non-Linux host can appear as null. An emulated x86 environment needs separate validation.

The [upstream build guide](https://github.com/anthropics/rattle/blob/main/rattle/README.md) describes Linux x86-64 with AVX2, memory and disk requirements, rustup and Bazelisk. Confirm the requirements for the exact revision you use. Rattle Check does not download or build a toolchain without a separate request.

## First checked target

Use a disposable, trusted copy of the upstream checkout. Follow the [Playground guide](guide.md#rattle-playground). The cat round trip checks one input. Inspect the actual proof records and exclusions before making a stronger claim.

## Portability

[Rust dialect rules](https://github.com/anthropics/rattle/blob/main/rattle/tests/dialect/README.md) affect panic behavior, arithmetic, casts and features. Keep the originating Rust build profile with each result. A successful test in one configuration may not apply to another.

[Program logic](https://github.com/anthropics/rattle/blob/main/rattle/docs/GUIDE.md) · [Upstream assumptions](https://github.com/anthropics/rattle/blob/main/rattle/docs/THREAT_MODEL.md)
