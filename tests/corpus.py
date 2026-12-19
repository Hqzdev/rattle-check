"""Measure the four independent fixtures and validate negative controls."""
import itertools
import json
import os
import runpy
import shutil
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def measure_intervals():
    merge = runpy.run_path(str(ROOT / "examples/intervals.py"))["merge"]
    intervals = list(itertools.combinations_with_replacement(range(5), 2))
    failures = [0, 0]
    for pair in itertools.product(intervals, repeat=2):
        expected = {i for a, b in pair for i in range(a, b + 1)}
        for fixed in (False, True):
            observed = {i for a, b in merge(pair, fixed=fixed) for i in range(a, b + 1)}
            failures[fixed] += observed != expected
    return [len(intervals) ** 2, *failures]


def run(*args, **kwargs):
    return subprocess.check_output(args, cwd=ROOT, timeout=120, **kwargs)


def measure():
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        run("rustc", "--edition=2021", "tests/ring.rs", "-o", work / "ring")
        for source in ("examples/queue.go", "tests/queue.go"):
            shutil.copy(ROOT / source, work / source.replace("/", "_"))
        queue = run("go", "run", *sorted(work.glob("*.go")),
                    env=dict(os.environ, GOCACHE=str(work / "cache"), GOTOOLCHAIN="local"))
        pages = json.loads(run("node", "tests/pages.ts"))
        return {
            "pages_by_size": pages,
            "cases_failures_control_failures": {
                "pages": [186, sum(r[1] for r in pages), sum(r[2] for r in pages)],
                "ring": json.loads(run(work / "ring")),
                "intervals": measure_intervals(),
                "queue": json.loads(queue),
            }
        }


if __name__ == "__main__":
    result = measure()
    for name, (count, detected, control) in result["cases_failures_control_failures"].items():
        if not (0 < detected <= count and control == 0):
            raise SystemExit(f"Unexpected fixture result for {name}")
    print(json.dumps(result, indent=2))
