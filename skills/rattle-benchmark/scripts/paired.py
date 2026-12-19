"""Paired wall times of trusted deterministic stdin/stdout programs."""
import json
import statistics
import subprocess
import sys
import time
from pathlib import Path


def sample(binary, data):
    start = time.perf_counter_ns()
    run = subprocess.run([binary], input=data, capture_output=True, timeout=30, check=True)
    return run.stdout, (time.perf_counter_ns() - start) / 1e6


def compare(first, second, data):
    programs = {"rust": first, "rattle": second}
    reference, _ = sample(first, data)
    rows = []
    for i in range(24):
        row = {}
        for name in (list(programs) if i % 2 == 0 else reversed(programs)):
            output, row[name] = sample(programs[name], data)
            if output != reference:
                raise ValueError(f"Output mismatch in {name} at round {i}")
        if i >= 4:
            rows.append(row)
    summary = {}
    for name in programs:
        times = [r[name] for r in rows]
        q1, median, q3 = statistics.quantiles(times, method="inclusive")
        summary[name] = {"median": median, "iqr": q3 - q1}
    return {"unit": "ms", "bytes": len(data), "warmups": 4, "pairs": rows, "summary": summary}


if __name__ == "__main__":
    if len(sys.argv) != 4:
        sys.exit("Usage: paired.py RUST RATTLE INPUT")
    rust, rattle, corpus = (Path(arg).resolve(strict=True) for arg in sys.argv[1:])
    print(json.dumps(compare(rust, rattle, corpus.read_bytes())))
