"""Run one checked sample from a trusted, prepared upstream checkout."""
import argparse
import json
import os
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from probe import inspect


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--trusted-checkout", type=Path, required=True,
                        help="Upstream rattle/ directory in a disposable trusted checkout")
    args = parser.parse_args()
    root = args.trusted_checkout.resolve()
    if not (root / "tests/programs/cat").is_dir():
        parser.error("Expected tests/programs/cat in the upstream rattle directory")
    os.chdir(root)
    state = inspect()
    print(json.dumps(state), flush=True)
    required = ("linux_x86_64", "avx2", "gcc", "bazel", "compiler")
    missing = [key for key in required if not state[key]]
    if missing:
        sys.exit("Not run. Missing prerequisites: " + ", ".join(missing))
    sample = b"hello\n"
    result = subprocess.run([state["bazel"], "run", "//tests/programs/cat"],
                            input=sample, stdout=subprocess.PIPE, check=True)
    if result.stdout != sample:
        sys.exit(f"Unexpected stdout: {result.stdout!r}")
    print("Round trip passed. Inspect the build configuration and proof records separately.")


if __name__ == "__main__":
    main()
