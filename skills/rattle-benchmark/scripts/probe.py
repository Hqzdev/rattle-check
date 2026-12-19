"""Read local prerequisites without installing or executing a toolchain."""
import json
import platform
import shutil
from pathlib import Path


def inspect():
    linux = platform.system() == "Linux"
    cpu = Path("/proc/cpuinfo")
    flags = cpu.read_text().split() if linux and cpu.is_file() else []
    return {
        "os": platform.system(),
        "arch": platform.machine(),
        "linux_x86_64": linux and platform.machine() == "x86_64",
        "avx2": "avx2" in flags if flags else None,
        "bazel": shutil.which("bazel"),
        "gcc": shutil.which("gcc"),
        "compiler": shutil.which("build/rattle") or shutil.which("rattle"),
    }


if __name__ == "__main__":
    print(json.dumps(inspect(), sort_keys=True))
