# Move a single Rust function

```text
$rattle-bridge Draft a Rattle equivalent of take in examples/limit.rs. Compare its two branches and boundary behavior. Skip Proof Reviewer and compilation.
```

Inspect the decisions for (0, 1), (1, 0), (3, 3) and (4294967295, 2). Expect 0, 0, 3 and 2. Neither branch needs arithmetic, so overflow is irrelevant to this particular function.

Run the next request only if you want a separate review.

```text
$proof-reviewer Compare examples/limit.rt and examples/limit-strong.rt against the minimum rule in examples/clauses.md.
```

The [weak version](../../examples/limit.rt) and the [stronger version](../../examples/limit-strong.rt) compute the same quantity. Their written obligations differ. Both remain uncompiled. A checked theorem about a port would still need a connection to the Rust semantics.

[Try the contract repair](../cheese/README.md) · [All exercises](../README.md)
