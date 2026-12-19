import json
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[1]


class Installation(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.project = Path(folder.name).resolve()
        self.codex = self.project / ".agents/skills"
        self.claude = self.project / ".claude/skills"

    def command(self, *args, success=True):
        result = subprocess.run([sys.executable, ROOT / "install.py", "both", self.project, *args],
                                capture_output=True, text=True)
        self.assertEqual(result.returncode == 0, success, result.stderr)

    def test_standalone_sources(self):
        for entry in (ROOT / "skills").glob("*/SKILL.md"):
            _, header, _ = entry.read_text().split("---", 2)
            self.assertIs(yaml.safe_load(header)["disable-model-invocation"], True)
            for guide in entry.parent.glob("references/*.md"):
                shared = ROOT / "references" / guide.name
                if shared.exists():
                    self.assertEqual(guide.read_bytes(), shared.read_bytes(), str(guide))
        for name in ("rattle-benchmark", "rattle-playground"):
            self.assertEqual((ROOT / "skills" / name / "scripts/probe.py").read_bytes(),
                             (ROOT / "probe.py").read_bytes())

    def test_profiles(self):
        self.command()
        self.assertEqual(len(list(self.codex.iterdir())), 9)
        self.assertEqual(len(list(self.claude.iterdir())), 9)
        for entry in self.codex.iterdir():
            other = self.claude / entry.name
            policy = yaml.safe_load((entry / "agents/openai.yaml").read_text())
            self.assertIs(policy["policy"]["allow_implicit_invocation"], False)
            self.assertFalse((other / "agents").exists())
            bodies = []
            for folder in (entry, other):
                _, header, body = (folder / "SKILL.md").read_text().split("---", 2)
                meta = yaml.safe_load(header)
                self.assertEqual(meta["name"], folder.name)
                self.assertTrue(meta["description"].strip())
                if folder == other:
                    self.assertIs(meta["disable-model-invocation"], True)
                bodies.append(body)
                for doc in folder.rglob("*.md"):
                    for link in re.findall(r"\]\((?!https://)([^)]+)\)", doc.read_text()):
                        target = (doc.parent / link).resolve()
                        self.assertTrue(target.is_relative_to(folder) and target.is_file(), link)
            self.assertEqual(*bodies)

    def test_selected_install_and_remove(self):
        self.command("rattle-scout")
        self.assertEqual([p.name for p in self.codex.iterdir()], ["rattle-scout"])
        self.command("rattle-scout", "--remove")
        self.assertFalse(list(self.codex.iterdir()) or list(self.claude.iterdir()))

    def test_protect_existing_files(self):
        self.command("proof-diff")
        marker = self.claude / "proof-diff/local.md"
        marker.write_text("keep")
        self.command("proof-diff", "--remove", success=False)
        self.command("proof-diff", success=False)
        self.assertEqual(marker.read_text(), "keep")
        self.assertTrue((self.codex / "proof-diff").exists())

    def test_bad_selection(self):
        self.command("../invalid", success=False)
        self.assertFalse(self.codex.exists())

    def test_outside_project(self):
        with tempfile.TemporaryDirectory() as outside:
            (self.project / ".claude").symlink_to(outside)
            self.command("proof-reviewer", success=False)
            self.assertFalse(list(Path(outside).iterdir()) or self.codex.exists())

    def test_probe(self):
        self.command("rattle-playground")
        probe = self.claude / "rattle-playground/scripts/probe.py"
        data = json.loads(subprocess.check_output([sys.executable, probe]))
        self.assertIsInstance(data["linux_x86_64"], bool)
        self.assertIn("compiler", data)

    def test_lab_rejects_unknown_tree(self):
        self.command("rattle-playground")
        script = self.codex / "rattle-playground/scripts/lab.py"
        run = subprocess.run([sys.executable, "-B", script, "--trusted-checkout", self.project],
                             capture_output=True)
        self.assertNotEqual(run.returncode, 0)
        self.assertIn(b"Expected tests/programs/cat", run.stderr)

    def test_runner_controls(self):
        self.command("rattle-benchmark")
        script = self.codex / "rattle-benchmark/scripts/paired.py"
        data = self.project / "input"
        data.write_text("sample")
        command = [sys.executable, script, "/bin/cat"]
        result = json.loads(subprocess.check_output([*command, "/bin/cat", data]))
        self.assertEqual(len(result["pairs"]), 20)
        failed = subprocess.run([*command, "/usr/bin/true", data], capture_output=True)
        self.assertIn(b"Output mismatch", failed.stderr)


class Evidence(unittest.TestCase):
    def test_contract_witness(self):
        allowed = [(q, a, out) for q in range(5) for a in range(5) for out in range(6)
                   if out <= a]
        self.assertIn((1, 1, 0), allowed)
        self.assertNotEqual(min(1, 1), 0)
        for q, a, out in allowed:
            self.assertEqual(out <= q and out in (q, a), out == min(q, a))

    def test_order_witness(self):
        before, after = [1, 2], [2, 1]
        self.assertEqual(len(before), len(after))
        self.assertNotEqual(before, after)
