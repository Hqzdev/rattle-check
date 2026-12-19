# Reading a verification report

A result is useful when you can identify its scope, input and method. Ask which revision, which property and which assumptions the result covers.

| Evidence | What you can say | What remains open |
| --- | --- | --- |
| Proposed rule | A reviewer suggested a requirement | Does the owner agree? |
| Counterexample | A reachable input contradicts the rule | What other inputs fail? |
| Passing examples | The observed outputs matched the oracle | What about untested inputs? |
| Finite enumeration | Every case in the named set was checked | Does the set cover the real domain? |
| Proof source | A proof text exists | Did the checker accept it for this target? |
| Checker record | A specific statement was accepted under stated assumptions | Does the statement express the intended rule? |

## A useful negative result

In the [shop exercise](../demo/cheese/README.md), a constant zero passes the stock limit. That result concerns the **contract**. The example implementation itself returns the correct minimum. A weak guarantee and a faulty implementation require different repairs.

## Before accepting a proof claim

Identify the build target and revision. Review enabled features, exclusions, foreign calls, axioms and termination assumptions. If the proof record belongs to another revision, mark it stale. A failing example and an accepted theorem can coexist when the theorem covers a narrower domain or a different property.

[Trust boundaries](rattle.md) · [Recorded trials](results.md)
