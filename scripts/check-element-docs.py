#!/usr/bin/env python3
"""Check the element pages in docs/elements against docs/elements/STANDARD.md.

    python3 scripts/check-element-docs.py              check every page
    python3 scripts/check-element-docs.py --self-test  corrupt a real page and require a failure
"""

import importlib.util
import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGES = ROOT / "docs" / "elements"
NOT_PAGES = {"README.md", "STANDARD.md"}

SECTIONS = [
    "Facts",
    "When to use",
    "Quick start",
    "Construction",
    "Appearance and states",
    "Layout",
    "Input and state",
    "Named control and agent",
    "Limits and edge cases",
    "Related",
    "Verified by",
]
FACTS = [
    "Type",
    "Crate",
    "Feature",
    "Source",
    "Role",
    "Agent actions",
    "State",
    "Checked at",
]
EXEMPT = {
    "NamedControl": "a wrapper that attaches a name; see docs/named-controls.md",
}
IMPL_WIDGET = re.compile(
    r"^impl(?:<[^>]*>)?\s+(?:Widget|StatefulWidget)(?:<[^>]*>)?\s+for\s+&?(?:'\w+\s+)?(?:mut\s+)?(\w+)",
    re.M,
)
NO_TEST = "`no test yet`"
TEST_REF = re.compile(r"`([\w./-]+\.rs)::(\w+)`")
SPAN = re.compile(r"`([^`]+)`")
PUB_FN = re.compile(r"^\s*pub\s+(?:const\s+)?(?:unsafe\s+)?fn\s+(\w+)", re.M)
LINK = re.compile(r"\]\(([^)#\s]+)(?:#[^)]*)?\)")
TICKET = re.compile(r"\bLT-\d+\b")
PATH_EXT = (".rs", ".md", ".toml", ".py", ".sh")


def outside_fences(text):
    """Yield (number, line) for lines that are not inside a code fence."""
    fenced = False
    for number, line in enumerate(text.splitlines(), 1):
        if line.lstrip().startswith("```"):
            fenced = not fenced
            continue
        if not fenced:
            yield number, line


def section_lines(text, heading):
    """The lines of one `## heading` section, outside code fences."""
    found, body = False, []
    for _, line in outside_fences(text):
        if line.startswith("## "):
            found = line[3:].strip() == heading
            continue
        if found:
            body.append(line)
    return body


def table_rows(lines):
    rows = []
    for line in lines:
        line = line.strip()
        if not line.startswith("|"):
            continue
        cells = [cell.strip() for cell in line.strip("|").split("|")]
        if all(re.fullmatch(r":?-{3,}:?", cell) for cell in cells):
            continue
        rows.append(cells)
    return rows[1:]


def block_for(source, name):
    """The text of every inherent `impl name` block in source."""
    code = "\n".join(line for line in source.splitlines() if not line.lstrip().startswith("//"))
    pattern = re.compile(r"^impl(?:<[^>]*>)?\s+" + re.escape(name) + r"(?:<[^>]*>)?\s*\{", re.M)
    blocks = []
    for found in pattern.finditer(code):
        depth, index = 1, found.end()
        while depth and index < len(code):
            depth += {"{": 1, "}": -1}.get(code[index], 0)
            index += 1
        blocks.append(code[found.end() : index])
    return blocks


def sources_of(row):
    """Parse the Source cell into [(path, [type filters])]."""
    sources = []
    for span in SPAN.findall(row):
        if span.endswith(".rs"):
            sources.append((span, []))
        elif sources:
            sources[-1][1].append(span)
    return sources


def check_page(text, root=ROOT):
    """Return the list of problems in one page's text."""
    problems = []
    lines = text.splitlines()
    if not lines or not lines[0].startswith("# "):
        return ["the first line is not a `# Name` heading"]
    summary = next((line for line in lines[1:] if line.strip()), "")
    if summary.startswith("#") or not summary:
        problems.append("no summary line under the title")

    headings = [line[3:].strip() for _, line in outside_fences(text) if line.startswith("## ")]
    if headings != SECTIONS:
        missing = [name for name in SECTIONS if name not in headings]
        extra = [name for name in headings if name not in SECTIONS]
        problems.append(
            f"sections must be exactly {SECTIONS}; missing {missing}, unexpected {extra}"
            if missing or extra
            else f"sections are out of order: {headings}"
        )
        return problems

    facts = {row[0]: row[1] for row in table_rows(section_lines(text, "Facts")) if len(row) == 2}
    labels = [row[0] for row in table_rows(section_lines(text, "Facts"))]
    if labels != FACTS:
        problems.append(f"Facts rows must be exactly {FACTS}, found {labels}")
    for label in FACTS:
        if label in facts and not facts[label]:
            problems.append(f"Facts row `{label}` is empty")

    prose = "\n".join(line for _, line in outside_fences(text))
    names = set()
    for span in SPAN.findall(prose):
        names.add(span)
        if "::" in span:
            names.add(span.rsplit("::", 1)[1])
    sources = sources_of(facts.get("Source", ""))
    if not sources:
        problems.append("Facts row `Source` names no `.rs` file")
    for path, types in sources:
        file = root / path
        if not file.is_file():
            problems.append(f"Source `{path}` does not exist")
            continue
        source = file.read_text()
        if types:
            body = "\n".join(chunk for name in types for chunk in block_for(source, name))
            if not body:
                problems.append(f"Source `{path}` has no impl block for {types}")
        else:
            body = source
        for method in sorted(set(PUB_FN.findall(body))):
            if method not in names:
                problems.append(f"public fn `{method}` of `{path}` is not on the page")

    refs = TEST_REF.findall(prose)
    for path, test in sorted(set(refs)):
        file = root / path
        if not file.is_file():
            problems.append(f"test file `{path}` does not exist")
        elif not re.search(rf"\bfn\s+{re.escape(test)}\s*\(", file.read_text()):
            problems.append(f"test `{test}` is not a fn in `{path}`")
    verified = [line for line in section_lines(text, "Verified by") if line.strip()]
    if not verified:
        problems.append("`Verified by` is empty")
    for line in verified:
        if not re.fullmatch(r"- " + TEST_REF.pattern, line.strip()):
            problems.append(f"`Verified by` line is not `- `path::test``: {line.strip()}")
    for number, cells in enumerate(table_rows(section_lines(text, "Limits and edge cases")), 1):
        if len(cells) != 3:
            problems.append(f"Limits row {number} does not have three cells")
        elif cells[2] != NO_TEST and not re.fullmatch(TEST_REF.pattern, cells[2]):
            problems.append(f"Limits row {number} has no test and is not marked {NO_TEST}")

    for span in SPAN.findall(prose):
        if "/" in span and span.endswith(PATH_EXT) and "::" not in span and " " not in span:
            if not (root / span).exists():
                problems.append(f"path `{span}` does not exist")
    for target in LINK.findall(prose):
        if "://" in target or target.startswith("mailto:"):
            continue
        if not (PAGES / target).resolve().exists():
            problems.append(f"link `{target}` does not exist")
    if TICKET.search(prose):
        problems.append("the page names a ticket")
    return problems


def pages():
    return sorted(path for path in PAGES.glob("*.md") if path.name not in NOT_PAGES)


def public_widgets(root=ROOT):
    """Names of public types in lunatui-widgets that implement Widget or StatefulWidget."""
    sources = [path.read_text() for path in sorted((root / "lunatui-widgets" / "src").rglob("*.rs"))]
    implemented = {name for text in sources for name in IMPL_WIDGET.findall(text)}
    declared = {
        name
        for text in sources
        for name in re.findall(r"^pub (?:struct|enum) (\w+)", text, re.M)
    }
    return sorted(implemented & declared)


def uncovered(texts, root=ROOT):
    """Problems for public widgets that no page names in its Type row, and stale exemptions."""
    named = set()
    for text in texts:
        for row in table_rows(section_lines(text, "Facts")):
            if len(row) == 2 and row[0] == "Type":
                named.update(re.findall(r"`(?:\w+::)*(\w+)`", row[1]))
    widgets = public_widgets(root)
    problems = [
        f"public widget `{name}` has no element page: add one, or name it in the Type row of an existing page"
        for name in widgets
        if name not in named and name not in EXEMPT
    ]
    problems += [
        f"exemption `{name}` is not a public widget any more: remove it"
        for name in EXEMPT
        if name not in widgets
    ]
    return problems


def site_builder():
    spec = importlib.util.spec_from_file_location(
        "build_site_elements", ROOT / "scripts" / "build-site-elements.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def check_all():
    failed = False
    found = pages()
    if not found:
        print("no element pages found")
        return 1
    for page in found:
        for problem in check_page(page.read_text()):
            print(f"{page.relative_to(ROOT)}: {problem}")
            failed = True
    for problem in uncovered([page.read_text() for page in found]):
        print(f"docs/elements: {problem}")
        failed = True
    for problem in site_builder().check():
        print(problem)
        failed = True
    if not failed:
        print(f"ok: {len(found)} element pages")
    return 1 if failed else 0


def self_test():
    names = ("tabs.md", "button.md")
    texts = {name: (PAGES / name).read_text() for name in names}
    for name, text in texts.items():
        problems = check_page(text)
        if problems:
            print(f"self-test: {name} must pass unmodified: {problems}")
            return 1
    tabs, button = texts["tabs.md"], texts["button.md"]

    def swap(text, one, two):
        a, b = f"## {one}\n", f"## {two}\n"
        return text.replace(a, "@@\n").replace(b, a).replace("@@\n", b)

    mutations = {
        "a deleted section": ("button.md", lambda t: t.replace("## Layout\n", "", 1)),
        "swapped sections": ("button.md", lambda t: swap(t, "Layout", "Input and state")),
        "a deleted Facts row": ("button.md", lambda t: re.sub(r"^\| Feature \|.*\n", "", t, flags=re.M)),
        "an undocumented method": ("button.md", lambda t: t.replace("`hit_area`", "`hit_areas`")),
        "an undocumented state method": ("tabs.md", lambda t: t.replace("`sync`", "`syncs`")),
        "a missing test": ("button.md", lambda t: t.replace("::centres_the_label_and_fills_the_area", "::no_such_test", 1)),
        "a bad source path": ("button.md", lambda t: t.replace("lunatui-widgets/src/button.rs", "lunatui-widgets/src/missing.rs", 1)),
        "no source": ("button.md", lambda t: re.sub(r"^\| Source \|.*\n", "| Source | none |\n", t, flags=re.M)),
        "an unmarked limit": ("button.md", lambda t: t.replace("`no test yet`", "TBD", 1)),
        "a ticket name": ("button.md", lambda t: t + "\nSee LT-123.\n"),
        "a dead link": ("button.md", lambda t: t.replace("(ui-button.md)", "(missing.md)", 1)),
    }
    failed = False
    for label, (name, mutate) in mutations.items():
        original = texts[name]
        changed = mutate(original)
        if changed == original:
            print(f"self-test: mutation `{label}` changed nothing")
            failed = True
            continue
        if check_page(changed):
            print(f"rejected: {label}")
        else:
            print(f"NOT REJECTED: {label}")
            failed = True
    del tabs, button
    every = [(PAGES / page.name).read_text() for page in pages()]
    if uncovered(every):
        print(f"self-test: every public widget must be covered: {uncovered(every)}")
        failed = True
    without = [text for text in every if "`lunatui_widgets::Tabs`" not in text]
    if len(without) == len(every) or not uncovered(without):
        print("NOT REJECTED: a public widget with no page")
        failed = True
    else:
        print("rejected: a public widget with no page")
    if not uncovered(every, ROOT / "docs"):
        print("NOT REJECTED: a stale exemption")
        failed = True
    else:
        print("rejected: a stale exemption")
    builder = site_builder()
    out = ROOT / "site" / "elements.html"
    current = out.read_text(encoding="utf-8")
    extra = {"file": "zz-new.md", "title": "ZzNew", "summary": "A new element.", "facts": {}}
    with tempfile.TemporaryDirectory() as tmp:
        stale = Path(tmp) / "elements.html"
        if builder.check(out):
            print("self-test: site/elements.html must be current")
            failed = True
        stale.write_text(current, encoding="utf-8")
        if not builder.check(stale, extra=[extra]):
            print("NOT REJECTED: a new element page that the site list lacks")
            failed = True
        else:
            print("rejected: a new element page that the site list lacks")
        stale.write_text(current.replace("<h3>", "<h3 >", 1), encoding="utf-8")
        if not builder.check(stale):
            print("NOT REJECTED: an edited site list")
            failed = True
        else:
            print("rejected: an edited site list")
        stale.unlink()
        if not builder.check(stale):
            print("NOT REJECTED: a missing site list")
            failed = True
        else:
            print("rejected: a missing site list")
    return 1 if failed else 0


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        sys.exit(self_test())
    if sys.argv[1:]:
        print(__doc__)
        sys.exit(2)
    sys.exit(check_all())
