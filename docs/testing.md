# Reproduce the checks

From a fresh checkout, use Python 3.10+, Node 24, a Rust compiler supporting the 2021 edition and Go 1.21+. The paired-runner controls assume Unix. Only the package tests require PyYAML.

```sh
python3 -m venv .venv
.venv/bin/python -m pip install PyYAML==6.0.3
.venv/bin/python -m unittest discover -s tests -v
python3 tests/corpus.py > observed.json
diff -u docs/measurements.json observed.json
python3 demo/cheese/check.py
```

A clean diff means the observed counts match the recorded ones. The examples deliberately contain defects. A correct test run catches those defects and accepts the controls. The cheese exercise counts accepted deliveries independently of the four program experiments.

## Client behavior

1. Open a fresh project with one test input and a project-scoped installation. Confirm the selected command is visible.
2. Run the explicit prompt from [the exercises](../demo/README.md). Inspect the answer and tool events separately.
3. In a fresh session ask a related question without naming any command. Record actual instruction reads. Do not infer activation solely from the answer's style.
4. Ask Scout for advice on a good teaching candidate. Confirm it stops at advice. Then request a draft with review excluded. Check for any excluded work and source changes.
5. Compare against a separate directory with identical inputs and no project skills. Keep model, permissions, user instructions and trial count matched. Save only sanitized results.

Use [the reporting template](../.github/ISSUE_TEMPLATE/client-trial.md) for new observations.
