# Independent fixtures

Each example is small enough to inspect before you run it. The defective versions are intentional. Do not copy them into applications.

| Input | Requirement | Independent check |
| --- | --- | --- |
| [pages.ts](pages.ts) | Use the fewest pages and no empty page | [Loop over page starts](../examples/corpus.rs) |
| [ring.rs](ring.rs) | Advance one slot with wraparound | [Last-slot branch](../examples/corpus.rs) |
| [intervals.rs](intervals.rs) | Preserve covered integers | [Set comparison](../examples/corpus.rs) |
| [queue.rs](queue.rs) | Return the requested prefix, capped at length | [Construct a prefix by iteration](../examples/corpus.rs) |

## Contract exercises

[limit.rs](limit.rs) contains the Rust minimum. [clauses.md](clauses.md) describes a weaker guarantee. [limit.rt](limit.rt) and [limit-strong.rt](limit-strong.rt) are uncompiled Rattle drafts for reading side by side. [order.md](order.md) explores length and sequence identity.

Run [the demo collection](../demo/README.md) for guided prompts or [reproduce all four domains](../docs/testing.md).
