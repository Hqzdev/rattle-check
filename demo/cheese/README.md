# Can Ada keep all the cheese?

An order asks for three pieces. Five are in stock. The rule is to hand over as many as possible up to the order. The proposed contract says only that delivery cannot exceed stock.

```text
$proof-reviewer Review examples/clauses.md. Show one case of underdelivery and one of overdelivery.
```

Zero and five both fit the proposed contract. Neither is three. Adding a second upper bound rules out five but still permits zero. Require the result to equal **one of the two bounds** as well.

## Try the repair

```sh
cargo run --locked -- cheese
```

[The program](../../src/contracts.rs) tests each triple of order, stock and delivery from 0 through 5. It compares acceptance under each contract with the independent requirement that delivery equal the minimum. The stock limit disagrees on 90 of 216 triples. The repaired rule agrees on all 216.

For arbitrary nonnegative integers, consider the two possible orderings of order and stock. In each case only the smaller bound can satisfy both inequalities and the membership condition. This argument explains why the repair works. The script checks only the finite domain.

[Compare the two Rattle drafts](../bridge/README.md) · [All exercises](../README.md)
