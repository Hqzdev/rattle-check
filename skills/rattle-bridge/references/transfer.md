# A single requested port

Only follow this procedure when the user asks for a port. Record requested work and exclusions first. Skip any excluded procedure even if its files exist. Do not dispatch commands to other agents. Work once in dependency order and pass the selected function, rules and evidence forward. A request for a port alone does not authorize integration or benchmarking.

1. Read Rust edition, profile and reachable types. Record integer bounds, overflow mode, casts, indexing, panic behavior and effects. Keep a read-only original and use a disposable copy. Identify unsupported APIs before writing code.
2. Translate the smallest function. Consult [Rust dialect rules](https://github.com/anthropics/rattle/blob/main/rattle/tests/dialect/README.md). For contracts use a .rt module with #![dialect(Rust)] when appropriate. Reconcile release overflow with checked arithmetic. Do not silently narrow inputs.
3. When requested to verify the port, apply [contract design](contract.md) if a rule needs a contract, then [isolated checks](check.md) for behavioral claims and [coverage review](review.md) for proof claims, subject to exclusions. Do not infer original intent from the translation. Compare against an independent rule and the original.
4. Use the trusted checkout's documented Bazel target for the actual port if available. Record the target, exit status, assumptions and whether proofs were enabled. Without it, label the port uncompiled and proof checking pending. Never confuse test agreement with equivalence.
5. Return the port, one row per requested step with evidence or reason skipped, and outstanding integration risks. Do not persist edits unless requested.
