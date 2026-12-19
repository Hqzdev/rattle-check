# Isolated check

1. Write the admissible domain and oracle before examining outputs. Prefer an independent formulation, such as a set of covered points for an interval algorithm. Preserve units and rounding policy. Do not use the implementation as its own oracle.
2. Inspect imports and initialization first. Work on trusted, pure code in a temporary directory with temporary caches, no credentials, no network and a read-only source tree. A temporary directory alone does not isolate arbitrary code. Use a real sandbox for execution. If those conditions cannot be met, leave execution pending.
3. Copy the minimal function and dependencies unchanged. Record versions and any necessary adaptation. Start with empty, singleton, exact-boundary and adjacent cases. Bound loops and time, record a seed for randomized cases, and compare against a known-correct control.
4. Reduce a failure one dimension at a time while preserving caller validity. Replay on the original copied implementation and a control. For a port, run both against the oracle. Matching bugs are still bugs.
5. Preserve a minimal reproduction in the response. Remove only the scratch directory you created, including on failure. Check original file status before and after. State any untested branch.
