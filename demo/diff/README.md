# A weaker guarantee hidden in a short edit

```text
$proof-diff Compare snapshots A and B in examples/order.md. Identify who can observe the change. Give the smallest distinguishing input.
```

An empty list cannot expose the change. For a one-element list, [7] can turn into [8] while length stays one. If you also insist on the same elements, [1, 2] can become [2, 1]. A caller that uses the first item as its highest priority now has a problem.

Check both directions. Every unchanged sequence retains its length. Length preservation alone permits many additional results. The input domain stayed the same.

[Read the snapshots](../../examples/order.md) · [All exercises](../README.md)
