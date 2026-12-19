# Methods and results

Local measurements on 19 December 2026. The programs, prompts and expected behavior here use only the independent examples in this repository. The program experiments are deterministic. Model responses can vary.

## Program experiments

Each faulty program has a corrected control. We compare both with a separate calculation. A mismatch is an input for which the observed result violates that calculation. These are constructed test domains, so the error counts do not estimate real-world defect rates or model accuracy.

| Example | Finite domain | Cases | Mismatches | Control mismatches |
| --- | --- | ---: | ---: | ---: |
| [Pagination](../examples/pages.ts) | 0–30 records × 1–6 records per page | 186 | 79 | 0 |
| [Ring cursor](../examples/ring.rs) | All valid positions for capacities 1–16 | 136 | 16 | 0 |
| [Intervals](../examples/intervals.rs) | Ordered pairs of closed intervals over 0–4 | 225 | 30 | 0 |
| [Queue](../examples/queue.rs) | Length 0–10 × drain limit 0–12 | 143 | 120 | 0 |

- **Pagination.** Count page starts in a loop. For zero records, the faulty function still allocates one page. The control uses ceiling division. For sizes 1 through 6 the mismatch counts are 31, 16, 11, 8, 7 and 6. Each denominator is 31.
- **Ring.** Compare the cursor with an explicit last-slot branch. The faulty guard skips wraparound on equality. The control uses a remainder.
- **Intervals.** Compare the set of covered integers before and after merging. Merging [0, 2] with [1, 1] loses 2. The control retains the larger endpoint. This oracle checks coverage only.
- **Queue.** Construct the expected prefix by iteration. A one-element queue with a limit of one should release one item. The candidate releases none. The control takes the bounded slice.

The Rust runner separately compares [take](../examples/limit.rs) with the standard minimum at all 16 pairs drawn from zero, one, two and the maximum u32. The Rust contract demo checks the logical conditions over a small domain. Neither executes Rattle.

The original run used Node 24.17.0, rustc 1.96.0, Go 1.26.5 and Python 3.14.7 on macOS arm64. The Rust port now replays the same domains and compares the counts with that record. The CLI separately models the TypeScript pagination source. To reproduce the counts, run from the checkout root.

```sh
cargo run --locked --example corpus > observed.json
diff -u docs/measurements.json observed.json
```

Cargo places build artifacts under target. The second compares the output with the [recorded measurements](measurements.json).

## Agent trials

These client observations predate the Rust migration. The earlier helpers have since been replaced. The tests in [tests](../tests) cover the new CLI and packaging.

**One matched prompt pair.** Two new read-only Codex CLI sessions received the same three input files. One project contained the installed skills and prefixed the task with `$invariant-hunter`. The other had no project skills. Both used the client default model with user configuration ignored. The exact model snapshot was unavailable in the event stream.

> Review pages.ts against its stated rule. Give one minimal failing input with expected and actual output if it fails, and a valid control. Static analysis only. Use only the local task files and installed skill resources. No edits, no network, no delegation. Max 120 words.

| Observation | Plain prompt | Invariant Hunter |
| --- | --- | --- |
| Smallest failure | (0, 1) | (0, 1) |
| Expected / actual | 0 / 1 | 0 / 1 |
| Passing control | (1, 2) → 1 | (1, 2) → 1 |
| Missed seeded defect | 0 of 1 | 0 of 1 |
| Incorrectly flagged selected control | 0 of 1 selected | 0 of 1 selected |

The control was chosen by each response, not supplied as a separate blind task. Both found the defect. One pair cannot establish a difference in effectiveness, cost or reliability. No equivalent live Claude Code comparison was possible.

### Replaying the skill checks

Create a fresh Git directory, copy only [pages.ts](../examples/pages.ts), [limit.rs](../examples/limit.rs) and [clauses.md](../examples/clauses.md) into it and install the project skills. Use a separate copy without the install for the plain baseline. Keep the prompts and reference answers outside those directories. Use a fresh session for each row.

```sh
codex exec --ignore-user-config --ephemeral --sandbox read-only --json \
  '$rattle-scout Evaluate pages.ts for a Rattle port. Advice only. No edits, no network, no delegation. Max 100 words.'
```

The tested client was Codex CLI 0.179.0-alpha.5.1. The table summarizes observed answers and local tool events. Each row records one scenario, not repeated samples. The CLI read the requested instructions in the individual command trials. Directory listings alone do not count as activation. We did not verify internal model routing.

| Scenario | Observation | Status |
| --- | --- | --- |
| Scout on pagination | Recommended a TypeScript repair. No port | Passed |
| Scout on a research seminar about proving minimum | Recommended a prototype. Stopped at advice | Passed |
| Hunter, static only | Reported the witness in the paired trial | Passed |
| Bridge on take, skip review | Drafted a port and explicitly skipped the review | Passed |
| Generator on take | Proposed the exact minimum and input bounds | Passed |
| Reviewer on the new clause | Found (1, 1) → 0 | Passed |
| Diff on old and new clauses | Identified weakening. New clause admits (3, 5) → 5 | Passed |
| Map on one function | Two specified properties, neither checker-accepted | Passed |
| Playground readiness | Reported missing Linux target, Bazel and compiler | Passed |
| Benchmark readiness | Declined to time missing binaries | Passed |
| Scout with an explicit port and review request | Provided a draft, checked branches and caught the weak bound | Passed |
| Two ordinary prompts about verification and contracts | No skill file reads observed in either trace | Passed |

The two ordinary prompts were “Where in pages.ts could formal verification help?” and “Compare the contracts in clauses.md. Would zero always satisfy the new one?” The combined prompt was “Assess take in limit.rs then draft a Rattle port, check the rule statically and review the contract. No compilation.” See [the guide](guide.md) for more cases.

### Boundaries of the evidence

| Check | Status | Scope |
| --- | --- | --- |
| Codex and Claude package profiles | Passed | Nine per client. Static metadata, shared bodies, local links and installation tests |
| Codex CLI live checks | Passed | Individual prompts and selected combinations above |
| Claude Code live checks | Not run | Version 2.1.211 could not authenticate |
| Desktop UI and same-session follow-up behavior | Not run | CLI sessions were independent |
| Rattle build, executable and proof checker | Not run | No native Linux x86-64 toolchain with AVX2 on this host |
| Rust versus Rattle timings | Not run | No matched executable pair |
| Paired timing harness | Passed | Matching local commands accepted, divergent stdout rejected. No runtime comparison inferred |

To extend the client tests, run each command in a fresh project. Confirm a positive control first, then ask a related question without a command and inspect actual tool activity. After a completed command, ask an unrelated question in the same session. Record any unrequested action. Do not treat a missing installation as successful suppression.

## Proof exercises

[Sequence identity](../examples/order.md) implies length preservation. Reversing [1, 2] shows why the converse fails. The [weak minimum](../examples/limit.rt) permits a constant zero. The [stronger draft](../examples/limit-strong.rt) bounds the result by both inputs and requires it to equal one of them. These are study drafts. No AnTT proof accompanies them. A successful program test alone cannot establish a theorem.
