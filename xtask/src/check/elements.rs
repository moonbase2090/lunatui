// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

mod sources;

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::Path;

use regex::Regex;

#[cfg(test)]
mod tests;

const PAGES: &str = "docs/elements";
const SECTIONS: [&str; 11] = [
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
];
const FACTS: [&str; 8] = [
    "Type",
    "Crate",
    "Feature",
    "Source",
    "Role",
    "Agent actions",
    "State",
    "Checked at",
];

struct Rules {
    span: Regex,
    test: Regex,
    inline_test: Regex,
    public_fn: Regex,
    link: Regex,
    ticket: Regex,
    type_name: Regex,
}

impl Rules {
    fn new() -> Result<Self, regex::Error> {
        Ok(Self {
            span: Regex::new(r"`([^`]+)`")?,
            test: Regex::new(r"^`([\w./-]+\.rs)::(\w+)`$")?,
            inline_test: Regex::new(r"`([\w./-]+\.rs)::(\w+)`")?,
            public_fn: Regex::new(r"(?m)^\s*pub\s+(?:const\s+)?(?:unsafe\s+)?fn\s+(\w+)")?,
            link: Regex::new(r"\]\(([^)#\s]+)(?:#[^)]*)?\)")?,
            ticket: Regex::new(r"\bLT-\d+\b")?,
            type_name: Regex::new(r"`(?:\w+::)*(\w+)`")?,
        })
    }
}

fn table<'a>(section: &[&'a str]) -> impl Iterator<Item = Vec<&'a str>> {
    section
        .iter()
        .map(|line| line.trim())
        .filter(|line| line.starts_with('|'))
        .map(|line| {
            line.trim_matches('|')
                .split('|')
                .map(str::trim)
                .collect::<Vec<_>>()
        })
        .filter(|row| {
            !row.iter().all(|cell| {
                let dashes = cell.trim_matches(':');
                dashes.len() >= 3 && dashes.bytes().all(|c| c == b'-')
            })
        })
        .skip(1)
}

struct Page<'a> {
    prose: String,
    sections: Vec<(&'a str, Vec<&'a str>)>,
}

impl<'a> Page<'a> {
    fn parse(text: &'a str) -> Self {
        let mut page = Self {
            prose: String::new(),
            sections: Vec::new(),
        };
        let mut fenced = false;
        for line in text.lines() {
            if line.trim_start().starts_with("```") {
                fenced = !fenced;
            } else if !fenced {
                page.prose.push_str(line);
                page.prose.push('\n');
                if let Some(name) = line.strip_prefix("## ") {
                    page.sections.push((name.trim(), Vec::new()));
                } else if let Some((_, lines)) = page.sections.last_mut() {
                    lines.push(line);
                }
            }
        }
        page
    }

    fn section(&self, name: &str) -> &[&'a str] {
        self.sections
            .iter()
            .find(|(heading, _)| *heading == name)
            .map_or(&[], |(_, body)| body)
    }
}

fn page_problems(
    text: &str,
    root: &Path,
    rules: &Rules,
    named: &mut BTreeSet<String>,
) -> io::Result<Vec<String>> {
    let page = Page::parse(text);
    let facts: Vec<_> = table(page.section("Facts")).collect();
    for row in &facts {
        if let ["Type", value] = row.as_slice() {
            named.extend(
                rules
                    .type_name
                    .captures_iter(value)
                    .map(|c| c[1].to_owned()),
            );
        }
    }
    let mut problems = Vec::new();
    if !text.starts_with("# ") {
        return Ok(vec!["the first line is not a `# Name` heading".into()]);
    }
    if text
        .lines()
        .skip(1)
        .find(|s| !s.trim().is_empty())
        .is_none_or(|line| line.starts_with('#'))
    {
        problems.push("no summary line under the title".into());
    }
    let headings: Vec<_> = page.sections.iter().map(|(heading, _)| *heading).collect();
    if headings != SECTIONS {
        problems.push(format!(
            "expected sections {SECTIONS:?}, found {headings:?}"
        ));
        return Ok(problems);
    }
    let labels: Vec<_> = facts.iter().map(|row| row[0]).collect();
    if labels != FACTS {
        problems.push(format!(
            "Facts rows must be exactly {FACTS:?}, found {labels:?}"
        ));
    }
    let mut source = "";
    for row in &facts {
        if let [label, value] = row.as_slice() {
            if value.is_empty() && FACTS.contains(label) {
                problems.push(format!("Facts row `{label}` is empty"));
            }
            if *label == "Source" {
                source = value;
            }
        }
    }
    let spans: BTreeSet<_> = rules
        .span
        .captures_iter(&page.prose)
        .filter_map(|c| c.get(1))
        .map(|m| m.as_str())
        .collect();
    sources::check(root, rules, source, &spans, &mut problems)?;
    check_references(&page, root, rules, &spans, &mut problems)?;
    Ok(problems)
}

fn check_references(
    page: &Page<'_>,
    root: &Path,
    rules: &Rules,
    spans: &BTreeSet<&str>,
    problems: &mut Vec<String>,
) -> io::Result<()> {
    let verified: Vec<_> = page
        .section("Verified by")
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if verified.is_empty() {
        problems.push("`Verified by` is empty".into());
    }
    for line in verified {
        if !line
            .strip_prefix("- ")
            .is_some_and(|s| rules.test.is_match(s))
        {
            problems.push(format!("invalid `Verified by` reference: {line}"));
        }
    }
    for (i, row) in table(page.section("Limits and edge cases")).enumerate() {
        match row.as_slice() {
            [_, _, test] if *test == "`no test yet`" || rules.test.is_match(test) => {}
            [_, _, _] => problems.push(format!(
                "Limits row {} has no test and is not marked `no test yet`",
                i + 1
            )),
            _ => problems.push(format!("Limits row {} does not have three cells", i + 1)),
        }
    }
    let references: BTreeSet<_> = rules
        .inline_test
        .captures_iter(&page.prose)
        .map(|c| {
            let (_, [path, test]) = c.extract();
            (path, test)
        })
        .collect();
    for (path, test) in references {
        let file = root.join(path);
        if file.is_file() {
            let pattern = Regex::new(&format!(r"\bfn\s+{}\s*\(", regex::escape(test)))
                .map_err(io::Error::other)?;
            if !pattern.is_match(&fs::read_to_string(file)?) {
                problems.push(format!("test `{test}` is not a fn in `{path}`"));
            }
        } else {
            problems.push(format!("test file `{path}` does not exist"));
        }
    }
    for span in spans {
        if span.contains('/')
            && !span.contains(' ')
            && !span.contains("::")
            && [".rs", ".md", ".toml", ".py", ".sh"]
                .iter()
                .any(|ext| span.ends_with(ext))
            && !root.join(span).exists()
        {
            problems.push(format!("path `{span}` does not exist"));
        }
    }
    for c in rules.link.captures_iter(&page.prose) {
        let target = &c[1];
        if !target.contains("://")
            && !target.starts_with("mailto:")
            && !root.join(PAGES).join(target).exists()
        {
            problems.push(format!("link `{target}` does not exist"));
        }
    }
    if rules.ticket.is_match(&page.prose) {
        problems.push("the page names a ticket".into());
    }
    Ok(())
}

pub(super) fn warnings(root: &Path) -> io::Result<Vec<String>> {
    let pages = root.join(PAGES);
    let rules = Rules::new().map_err(io::Error::other)?;
    let mut named = BTreeSet::new();
    let mut found = Vec::new();
    let mut count = 0;
    for entry in fs::read_dir(&pages)? {
        let path = entry?.path();
        if path.extension().is_none_or(|ext| ext != "md")
            || path.ends_with("README.md")
            || path.ends_with("STANDARD.md")
        {
            continue;
        }
        count += 1;
        let problems = fs::read_to_string(&path)
            .and_then(|text| page_problems(&text, root, &rules, &mut named))
            .unwrap_or_else(|error| vec![error.to_string()]);
        for problem in problems {
            found.push(format!("{}: {problem}", path.display()));
        }
    }
    if count == 0 {
        found.push(format!("{PAGES}: no element pages found"));
    }
    for problem in sources::coverage(root, &named)
        .unwrap_or_else(|error| vec![format!("widget coverage: {error}")])
    {
        found.push(format!("{PAGES}: {problem}"));
    }
    found.sort();
    Ok(found)
}
