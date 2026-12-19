# Coverage review

Build a trace from each stated requirement to a specific precondition, postcondition or termination claim. Test satisfiability first. An impossible precondition admits no calls. A return-only guarantee may hold for a program that never returns.

Try a constant result, dropped or duplicated elements, a boundary error, a panic and a silent state change. Show a reachable input and an incorrect result that still satisfies all applicable clauses. If a clause blocks that example, drop it. Do not claim a theorem from a few examples.

Inspect the exact build target, revision, imported specifications, unchecked modules, foreign assumptions, axioms and checker output. Separate acceptance of a particular theorem from adequacy of its statement. Where available inspect the executable verdict and its assumptions. Report missing evidence explicitly. See [upstream trust boundaries](https://github.com/anthropics/rattle/blob/main/rattle/docs/THREAT_MODEL.md).
