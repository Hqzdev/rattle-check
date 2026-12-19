"""Install self-contained project skills with no global configuration changes."""
import argparse
import shutil
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent
SKILLS = ROOT / "skills"
CLIENTS = {"codex": ".agents", "claude": ".claude"}
TRANSFER = ("transfer", "check", "review", "contract")
GUIDES = {
    "rattle-scout": TRANSFER,
    "rattle-bridge": TRANSFER,
    "invariant-hunter": ("check",),
    "proof-reviewer": ("review",),
    "proof-diff": ("review",),
    "contract-generator": ("contract",),
}


class Package:
    def __init__(self, project, client, name):
        self.source = SKILLS / name
        self.client = client
        self.target = project / CLIENTS[client] / "skills" / name
        if not self.target.resolve().is_relative_to(project.resolve()):
            raise ValueError(f"Outside project: {self.target}")

    def check_removal(self):
        if self.target.is_symlink() or not self.target.is_dir():
            raise ValueError(f"Missing or linked package: {self.target}")
        with tempfile.TemporaryDirectory() as temp:
            clean = Package(Path(temp), self.client, self.source.name)
            clean.install()
            if self.contents() != clean.contents():
                raise ValueError(f"Package has local changes: {self.target}")

    def contents(self):
        files = {}
        for item in self.target.rglob("*"):
            if item.is_symlink():
                raise ValueError(f"Unexpected link: {item}")
            files[item.relative_to(self.target)] = None if item.is_dir() else item.read_bytes()
        return files

    def install(self):
        self.target.mkdir(parents=True)
        for item in self.source.iterdir():
            if item.is_dir() and (item.name != "agents" or self.client == "codex"):
                shutil.copytree(item, self.target / item.name, ignore=shutil.ignore_patterns("__pycache__"))
        body = (self.source / "SKILL.md").read_text()
        body = body.replace("](../../references/", "](references/")
        body = body.replace("](../../probe.py)", "](scripts/probe.py)")
        if self.client == "claude":
            body = body.replace("---\n", "---\ndisable-model-invocation: true\n", 1)
        for guide in GUIDES.get(self.source.name, ()):
            folder = self.target / "references"
            folder.mkdir(exist_ok=True)
            shutil.copyfile(ROOT / "references" / f"{guide}.md", folder / f"{guide}.md")
        if self.source.name in ("rattle-playground", "rattle-benchmark"):
            folder = self.target / "scripts"
            folder.mkdir(exist_ok=True)
            shutil.copyfile(ROOT / "probe.py", folder / "probe.py")
        (self.target / "SKILL.md").write_text(body)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("client", choices=[*CLIENTS, "both"])
    parser.add_argument("project", type=Path)
    parser.add_argument("names", nargs="*")
    parser.add_argument("--remove", action="store_true", help="Remove only unmodified packages")
    args = parser.parse_args()
    if not args.project.is_dir():
        parser.error("Provide an existing project directory")
    available = sorted(p.parent.name for p in SKILLS.glob("*/SKILL.md"))
    names = list(dict.fromkeys(args.names or available))
    if set(names) - set(available):
        parser.error("Available skills: " + ", ".join(available))
    clients = CLIENTS if args.client == "both" else [args.client]
    packages = [Package(args.project, c, n) for c in clients for n in names]
    if args.remove:
        for package in packages:
            package.check_removal()
        for package in packages:
            shutil.rmtree(package.target)
            print("Removed", package.target)
        return
    for package in packages:
        if package.target.exists() or package.target.is_symlink():
            parser.error(f"Refusing to overwrite {package.target}")
    for package in packages:
        package.install()
        print("Installed", package.target)


if __name__ == "__main__":
    main()
