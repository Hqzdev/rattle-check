# Specify wraparound

```text
$contract-generator Draft a contract for advance in examples/ring.rs. The cursor always points at a valid slot. Include a capacity of one.
```

A caller may choose any positive capacity and any cursor below it. The next cursor must be zero at the last position and the current cursor plus one elsewhere. Merely promising an in-range value would allow a function that always returns zero.

Check a one-slot buffer. The only valid input position is zero. The faulty implementation returns one. Reject any proposed precondition that rules out this call.

[Run the Rust cases](../../examples/corpus.rs) · [All exercises](../README.md)
