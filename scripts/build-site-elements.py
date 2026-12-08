#!/usr/bin/env python3
"""Generate site/elements.html from the element pages in docs/elements.

    python3 scripts/build-site-elements.py           write site/elements.html
    python3 scripts/build-site-elements.py --check   fail if the file is out of date

A page appears on the site when its file is added to docs/elements. The title
is the `# ` heading, the summary is the line under it, and the crate, feature
and agent actions come from the Facts table.
"""

import html
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGES = ROOT / "docs" / "elements"
OUT = ROOT / "site" / "elements.html"
NOT_PAGES = {"README.md", "STANDARD.md"}
BLOB = "https://github.com/moonbase2090/lunatui/blob/main/docs/elements/"
FIELDS = [("Crate", "Crate"), ("Feature", "Feature"), ("Agent actions", "Agent actions")]
CODE = re.compile(r"`([^`]+)`")
LINK = re.compile(r"\[([^\]]+)\]\([^)]*\)")


def plain(text):
    """Inline markdown to escaped HTML: code spans and links only."""
    text = LINK.sub(lambda m: m.group(1), text)
    out, last = [], 0
    for match in CODE.finditer(text):
        out.append(html.escape(text[last : match.start()]))
        out.append("<code>" + html.escape(match.group(1)) + "</code>")
        last = match.end()
    out.append(html.escape(text[last:]))
    return "".join(out)


def read_page(path):
    lines = path.read_text(encoding="utf-8").splitlines()
    if not lines or not lines[0].startswith("# "):
        raise SystemExit(f"{path.name}: the first line must be a `# Title` heading")
    summary = next((line for line in lines[1:] if line.strip()), "")
    if summary.startswith("#"):
        raise SystemExit(f"{path.name}: a summary line must follow the title")
    facts = {}
    in_facts = False
    for line in lines:
        if line.startswith("## "):
            in_facts = line[3:].strip() == "Facts"
        elif in_facts and line.startswith("|"):
            cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
            if len(cells) >= 2 and cells[0] not in ("Row", "---"):
                facts[cells[0]] = cells[1]
    return {
        "file": path.name,
        "title": lines[0][2:].strip(),
        "summary": summary.strip(),
        "facts": facts,
    }


def entry(page):
    rows = []
    for label, key in FIELDS:
        value = page["facts"].get(key)
        if value:
            rows.append(f"<dt>{label}</dt><dd>{plain(value)}</dd>")
    return (
        f'<li class="entry" data-name="{html.escape(page["title"].lower(), quote=True)}">'
        f'<h3><a href="{BLOB}{page["file"]}">{plain(page["title"])}</a></h3>'
        f'<p>{plain(page["summary"])}</p><dl>{"".join(rows)}</dl></li>'
    )


def render(pages):
    items = "\n".join(entry(p) for p in sorted(pages, key=lambda p: p["title"].lower()))
    body = f'<ul class="entries">\n{items}\n</ul>'
    return f"""<!doctype html>
<html lang="en"><head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Elements — Lunatui</title>
<link rel="icon" href="favicon.svg" type="image/svg+xml">
<meta name="description" content="Every Lunatui element, with its crate, feature and agent actions.">
<link rel="stylesheet" href="assets/elements.css">
</head>
<body>
<header class="nav"><div class="bar">
 <a class="logo" href="index.html">Lunatui</a>
 <span class="links"><a class="back" href="index.html">Back to the site</a><a class="back" href="https://try.lunatui.com" target="_blank" rel="noopener">Try it in your browser</a></span>
</div></header>
<main>
 <h1>Elements</h1>
 <p class="lede">{len(pages)} pages, one per element. Each page says what the element is for, how to draw it, and how a person and an agent drive it. This list is generated from the element pages on GitHub.</p>
 <label class="sr" for="finder" hidden>Filter elements</label>
 <input class="finder" id="finder" type="search" placeholder="Filter by name" autocomplete="off" hidden>
 <p class="none" id="none" hidden>No element matches.</p>
{body}
</main>
<footer><div class="bar">
 <div>Rust terminal UI library · MIT License</div>
 <nav aria-label="Footer"><a href="index.html">Home</a><a href="https://try.lunatui.com" target="_blank" rel="noopener">Try it in your browser</a><a href="https://github.com/moonbase2090/lunatui">Source</a></nav>
</div></footer>
<script src="assets/elements.js" defer></script>
</body></html>
"""


def build(extra=()):
    pages = [read_page(p) for p in sorted(PAGES.glob("*.md")) if p.name not in NOT_PAGES]
    pages.extend(extra)
    return render(pages), len(pages)


def check(out=OUT, extra=()):
    """Return a list of problems; empty when `out` matches the element pages."""
    text, _ = build(extra)
    if not out.exists():
        return [f"site/elements.html is missing; run python3 scripts/build-site-elements.py"]
    if out.read_text(encoding="utf-8") != text:
        return [f"site/elements.html is out of date; run python3 scripts/build-site-elements.py"]
    return []


def main(argv):
    if argv == ["--check"]:
        problems = check()
        for problem in problems:
            print(problem)
        if not problems:
            print("ok: site/elements.html is current")
        return 1 if problems else 0
    if argv:
        print(__doc__)
        return 2
    text, count = build()
    OUT.write_text(text, encoding="utf-8")
    print(f"wrote {OUT.relative_to(ROOT)} with {count} pages")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
