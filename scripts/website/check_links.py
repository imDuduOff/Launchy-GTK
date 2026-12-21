#!/usr/bin/env python3
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import urlparse

ROOT = Path(__file__).resolve().parents[2]
WEBSITE = ROOT / "website"

class Links(HTMLParser):
    def __init__(self):
        super().__init__()
        self.references = []

    def handle_starttag(self, tag, attrs):
        values = dict(attrs)
        for key in ("href", "src"):
            if key in values:
                self.references.append(values[key])

errors = []
for page in WEBSITE.rglob("*.html"):
    parser = Links()
    parser.feed(page.read_text(encoding="utf-8"))
    for reference in parser.references:
        parsed = urlparse(reference)
        if parsed.scheme or reference.startswith(("mailto:", "#", "data:")):
            continue
        target = (page.parent / parsed.path).resolve()
        if not target.exists():
            errors.append(f"{page.relative_to(ROOT)}: {reference}")
if errors:
    raise SystemExit("Broken local references:\n" + "\n".join(errors))
print("Website local references are valid")
