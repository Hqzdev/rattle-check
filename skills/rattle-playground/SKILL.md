---
disable-model-invocation: true
name: rattle-playground
description: "Inspect a local Rattle environment and run a trusted upstream example only when explicitly requested."
---

# Rattle Playground

Check for the Rattle Check Rust CLI. If absent, link [installation](https://github.com/Hqzdev/rattle-check/blob/main/docs/install.md) and state that execution is pending. Never install software or download an image automatically.

Run `rattle-check doctor --json` or supply a trusted upstream rattle directory as its positional argument. Inspect each field. A successful diagnostic alone does not establish native execution or checked proofs. For a readiness request stop here.

For a requested run in a trusted, disposable checkout, use `rattle-check playground --trusted-checkout PATH` and [the lab procedure](references/lab.md). Bazel may fetch dependencies. Stop if the host, permissions or prerequisites are unsuitable. Never silently skip checking. Report the revision, target, exit status, expected and actual observations and proof evidence separately.

Honor exclusions and leave the user's source tree unchanged. Never invoke this skill on a later turn without a request.
