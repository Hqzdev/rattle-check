"""Render the README figure from the recorded page-count experiment."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
rows = json.loads((ROOT / "docs/measurements.json").read_text())["pages_by_size"]
parts = ['''<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="532" viewBox="0 0 1200 532">
<title>Page-count errors by page size</title>
<desc>Each row tests 31 input sizes, from zero to thirty records. Bar lengths count mismatches with the independent oracle.</desc>
<rect width="1200" height="532" fill="#f8f8f5"/>
<g font-family="Arial, sans-serif" fill="#202930">
<text x="42" y="56" font-family="Georgia, serif" font-size="38">Page-count errors</text>
<text x="1150" y="54" text-anchor="end" font-size="24" fill="#57646d">31 inputs per row</text>
<g font-size="24">
<text x="42" y="115">Page size</text>
<text x="254" y="115">Incorrect results</text>
<text x="1150" y="115" text-anchor="end">Control</text>''']
for tick in range(0, 32, 5):
    x = 254 + tick * 23
    parts.append(f'<path d="M{x} 138V457" stroke="#d6dbdc" stroke-width="1.5"/>')
    parts.append(f'<text x="{x}" y="493" text-anchor="middle">{tick}</text>')
for index, (size, errors, control) in enumerate(rows):
    y = 164 + index * 53
    width = 23 * errors
    parts.append(f'<text x="42" y="{y+8}">{size}</text>')
    parts.append(f'<rect x="254" y="{y-12}" width="{width}" height="24" fill="#375b70"/>')
    parts.append(f'<text x="{268+width}" y="{y+8}">{errors}</text>')
    parts.append(f'<text x="1150" y="{y+8}" text-anchor="end">{control}</text>')
parts.append('</g></g></svg>')
(ROOT / "assets/readme/pages.svg").write_text("\n".join(parts) + "\n")
