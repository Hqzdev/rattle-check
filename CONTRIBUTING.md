# Contributing to Rattle Check

The most useful contribution is a small case that changes a decision. Start with a documented rule, one valid input and a wrong output that still slips through.

## Add an example

1. Write original, standalone code with no customer data or private paths. State the input domain and units.
2. Include a failing variant, a corrected control and an independent check. Explain why the witness is reachable.
3. Add a short exercise under [demo](demo/README.md). Keep expected answers outside the agent's input directory during evaluation.
4. Run [the local tests](docs/testing.md). Explain changed counts in the pull request.

## Change a skill

Keep each package independently installable. Update [shared procedures](references) together with the packaged copies and keep both manual invocation settings. Check a positive request, a related ordinary prompt and a request excluding an optional step.

When reporting a client result, include the version, installation method and observed action. Clearly identify untested configurations. Report sensitive issues through [the private process](SECURITY.md).
