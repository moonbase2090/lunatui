// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use std::fs;
use std::io;
use std::path::Path;

use super::warnings;

const PAGE: &str = include_str!("../../../tests/fixtures/element.md");
const SOURCE: &str = "pub struct Demo;
impl Demo {
    pub fn new() -> Self { Self }
}
impl Widget for Demo {}
pub struct Block;
impl Widget for Block {}
pub struct NamedControl;
impl Widget for NamedControl {}
impl Block { pub fn unrelated() {} }
fn builds() {}
";

fn fixture(root: &Path) -> io::Result<()> {
    fs::create_dir_all(root.join("lunatui-widgets/src"))?;
    fs::write(root.join("lunatui-widgets/src/demo.rs"), SOURCE)?;
    fs::create_dir_all(root.join("docs/elements"))?;
    fs::write(root.join("docs/elements/STANDARD.md"), "")?;
    fs::write(root.join("docs/elements/demo.md"), PAGE)
}

#[test]
fn damaged_pages_report_the_broken_rule() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    fixture(root)?;
    assert_eq!(warnings(root)?, Vec::<String>::new());
    let cases = [
        ("## Layout\n", "", "expected sections"),
        (
            "## Layout\n## Input and state",
            "## Input and state\n## Layout",
            "expected sections",
        ),
        ("| Feature |", "| Other |", "Facts rows"),
        ("`Demo::new`", "`Demo::other`", "public fn `new`"),
        ("::builds", "::missing_test", "test `missing_test`"),
        (
            "lunatui-widgets/src/demo.rs",
            "missing.rs",
            "Source `missing.rs`",
        ),
        (
            "`lunatui-widgets/src/demo.rs`",
            "none",
            "names no `.rs` file",
        ),
        ("`no test yet`", "TBD", "has no test"),
        ("(STANDARD.md)", "(missing.md)", "link `missing.md`"),
        ("fixture", concat!("LT-", "123"), "page names a ticket"),
        (
            "demo::Demo",
            "demo::Other",
            "public widget `Demo` has no element page",
        ),
    ];
    let page = PAGE.replace("\r\n", "\n");
    for (from, to, expected) in cases {
        fs::write(root.join("docs/elements/demo.md"), page.replace(from, to))?;
        let issues = warnings(root)?;
        assert!(
            issues.iter().any(|s| s.contains(expected)),
            "{expected}: {issues:?}"
        );
    }
    Ok(())
}

#[test]
fn empty_page_directory_and_stale_exemptions_are_reported() -> io::Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    fixture(root)?;
    fs::remove_file(root.join("docs/elements/demo.md"))?;
    fs::write(
        root.join("lunatui-widgets/src/demo.rs"),
        SOURCE.replace("pub struct Block;", ""),
    )?;
    let issues = warnings(root)?;
    assert!(issues.iter().any(|s| s.contains("no element pages found")));
    assert!(issues.iter().any(|s| s.contains("exemption `Block`")));
    Ok(())
}
