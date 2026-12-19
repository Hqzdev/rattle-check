import re
import runpy
import unittest
from pathlib import Path
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parents[1]


class Documentation(unittest.TestCase):
    def test_relative_links(self):
        for folder in (".", "docs", "demo", "examples", ".github", "skills", "references"):
            pattern = "*.md" if folder == "." else "**/*.md"
            for page in (ROOT / folder).glob(pattern):
                text = page.read_text()
                links = re.findall(r'\]\(([^)]+)\)|(?:src|href)="([^"]+)"', text)
                for markdown, html in links:
                    url = urlsplit(markdown or html)
                    if url.scheme or not url.path:
                        continue
                    target = (page.parent / unquote(url.path)).resolve()
                    with self.subTest(page=page, link=url.path):
                        self.assertTrue(target.is_relative_to(ROOT))
                        self.assertTrue(target.exists())

    def test_each_command_has_a_walkthrough(self):
        index = (ROOT / "README.md").read_text()
        for skill in (ROOT / "skills").glob("*/SKILL.md"):
            name = skill.parent.name
            match = re.search(rf"\[{name}\]\((demo/[^)]+)\)", index)
            self.assertIsNotNone(match, name)
            self.assertIn("$" + name, (ROOT / match.group(1)).read_text())

    def test_stock_contract(self):
        demo = runpy.run_path(str(ROOT / "demo/cheese/check.py"))
        weak = list(demo["discrepancies"](5, demo["stock_limit"]))
        self.assertIn((3, 5, 0, 3), weak)
        self.assertEqual(len(weak), 90)
        self.assertEqual(list(demo["discrepancies"](5, demo["exact_delivery"])), [])
