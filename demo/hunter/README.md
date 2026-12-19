# The disappearing endpoint

```text
$invariant-hunter Review the default merge in examples/intervals.py. The set of covered integers must stay unchanged. Find a small reachable failure and a passing control.
```

Use nested intervals. The input [0, 2] followed by [1, 1] covers 0, 1 and 2. A faulty update shrinks the right endpoint to 1. The control keeps the greater endpoint.

```sh
python3 -c 'from examples.intervals import merge; print(merge([(0,2),(1,1)]), merge([(0,2),(1,1)], fixed=True))'
```

Coverage alone does not require a minimal number of intervals. Ask for that property separately if your application needs it. Never run an unfamiliar repository just to reproduce an example.

[See the finite search](../../tests/corpus.py) · [All exercises](../README.md)
