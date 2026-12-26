#!/usr/bin/env python3
"""Check that the required documents exist, are dated, and link to real files."""
# SPDX-License-Identifier: Apache-2.0
import pathlib
import re
import sys
import urllib.parse

ROOT = pathlib.Path(__file__).resolve().parent.parent
REQUIRED = [
    "README.md", "LICENSE", "AGENTS.md", "SECURITY.md",
    "docs/CHANGELOGS.md", "docs/IMPLEMENTED FEATURES.md", "docs/PLANNED FEATURES.md",
    "docs/ROADMAP.md", "docs/ARCHITECTURE.md", "docs/COMPETITIVE-OBJECTIVES.md", "docs/INTEGRATIONS.md", "docs/TESTING.md", "docs/UPSTREAM-AUDIT.md",
]
errors = [f"missing: {name}" for name in REQUIRED if not (ROOT / name).is_file()]

for path in sorted(ROOT.rglob("*.md")):
    name = path.relative_to(ROOT)
    text = path.read_text(encoding="utf-8")
    if not re.search(r"\| Internal document revision \| rev\.\d+ \|", text):
        errors.append(f"{name}: no internal revision")
    if not re.search(r"\| Last edited \| \d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(Z|[+-]\d\d:\d\d) \|", text):
        errors.append(f"{name}: no last-edited time")
    for target in re.findall(r"\]\(([^)\s]+)\)", text):
        if re.match(r"(https?:|mailto:|#)", target):
            continue
        file = urllib.parse.unquote(target.split("#")[0])
        if not (path.parent / file).exists():
            errors.append(f"{name}: broken link {target}")

print("\n".join(errors) if errors else "Documents are complete.")
sys.exit(1 if errors else 0)
