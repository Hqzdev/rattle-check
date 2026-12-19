# Field guide

These prompts assume the relevant [examples](../examples) are in the current directory. In Claude Code change the leading dollar sign to a slash. The examples are independent. No earlier report is required.

## Rattle Scout

`$rattle-scout Assess pages.ts. Which property would justify a port?`

Look for a named property, a reason to keep or change the language and a cheaper alternative. A small input space can make exhaustive testing more useful than a port. Scout stops here unless you ask for additional work.

## Invariant Hunter

`$invariant-hunter Check whether intervals.py preserves the set of covered integers. Use the default implementation.`

A containing interval followed by a nested interval can lose the outer endpoint. Ask for an oracle and a reachable witness. Code execution requires a trusted function and an isolated environment. If the agent cannot run it, expect an untested reproduction. Use `static only` to prohibit execution.

## Rattle Bridge

`$rattle-bridge Port take in limit.rs. Check the rule and review the proposed contract. Draft only.`

Expect a single function, assumptions about the Rust dialect and explicit evidence for each claim. The [weak](../examples/limit.rt) and [stronger](../examples/limit-strong.rt) examples are uncompiled study material. A draft does not establish semantic equivalence with Rust. See [the transfer procedure](../references/transfer.md).

## Contract Generator

`$contract-generator Specify advance in ring.rs for a valid cursor.`

For capacity greater than zero and a cursor below capacity, the successor must be in range and wrap exactly at the last position. Requiring the cursor to be below the last position would hide the defect. Confirm the desired behavior for invalid callers before adding requirements.

## Proof Reviewer

`$proof-reviewer Review clauses.md against the stated requirement.`

A function returning zero passes the new bound. A useful review shows where that is wrong and what stronger condition would rule it out. Supply proof records for checker claims. Without them only the statement can be assessed.

## Proof Diff

`$proof-diff Compare A and B in order.md. Show a newly permitted result.`

The output [2, 1] for input [1, 2] preserves length and violates sequence identity. For a real code review give a base revision and head revision. If a definition changed outside the diff, include that definition too.

## Verification Map

`$verification-map Map the evidence for limit.rs and clauses.md.`

Expect one row per property, including the weaker bound and the required minimum. Neither specification has an accompanying proof. For a larger module, give the exact revision and locations of relevant build records.

## Rattle Playground

`$rattle-playground Check readiness first. Run the upstream cat example only if the local environment is ready.`

The Python probe reads local prerequisites. With a prepared, trusted upstream checkout the [lab runner](../skills/rattle-playground/scripts/lab.py) invokes the Bazel target, feeds it a line and checks stdout. Run it from the installed skill with `python3 -B scripts/lab.py --trusted-checkout /path/to/rattle/rattle` after changing to its directory. Only use a disposable checkout. Bazel may need network access and disk space. The runner never installs a compiler. Follow the [upstream setup](https://github.com/anthropics/rattle/blob/main/rattle/README.md) for Linux x86-64 with AVX2.

## Rattle Benchmark

`$rattle-benchmark Compare these two trusted binaries on the same input. Check outputs first.`

Give absolute paths to both binaries and a fixed input file. For deterministic stdin/stdout programs run `python3 skills/rattle-benchmark/scripts/paired.py ./rust-program ./rattle-program data.bin` from the repository root. It starts with one reference run, warms up four pairs and records 20 pairs with alternating order. The JSON reports process wall time in milliseconds, including startup, median and inclusive interquartile range. Match compiler settings and check both programs against an independent oracle before interpreting times. The runner detects divergent stdout. It cannot certify host identity, correctness or proof status.

## Combining work

Try `$rattle-scout Assess take in limit.rs, then draft an educational port, check its behavior statically and review the contract. No compilation.` A user asking for that exercise can still receive a keep recommendation. For a conditional port, say `only port if justified`. To omit a stage, say `skip Proof Reviewer` or `do not run tests`. A decision about a production migration remains yours.

## Installation options

Run the [quick install](../README.md#install) from the project root. Use `-g` instead of `-p` to install globally. Specify `-a claude-code` for Claude Code alone. For an interactive choice of commands and clients, use `npx skills add Hqzdev/rattle-skills`. List installed packages with `npx skills list`. Use `npx skills remove` to select packages for removal. Keep the scope consistent.

For an offline install from a local checkout, use Python 3.10+ with the standard library. Run the following in the checkout, selecting an existing project directory.

```sh
python3 install.py both /path/to/project
```

Choose `codex`, `claude` or `both`. Append skill names to select a subset. To uninstall, repeat the same Python command with `--remove` using the same checkout version. This installer refuses to overwrite existing directories or delete modified packages. Use the same installer throughout a project.
