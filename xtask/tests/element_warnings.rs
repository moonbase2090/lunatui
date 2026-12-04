// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

use std::fs;
use std::io;
use std::process::Command;

#[test]
fn element_warnings_keep_the_existing_check_exit_status() -> io::Result<()> {
    let repo = tempfile::tempdir()?;
    let root = repo.path();
    fs::create_dir_all(root.join("docs/elements"))?;
    fs::create_dir_all(root.join("lunatui-widgets/src"))?;
    fs::write(root.join("docs/lints.md"), "")?;
    fs::write(root.join("docs/elements/demo.md"), "Missing a title\n")?;
    for args in [["init", "--quiet"], ["add", "."]] {
        assert!(
            Command::new("git")
                .current_dir(root)
                .args(args)
                .status()?
                .success()
        );
    }

    let run = || {
        Command::new(env!("CARGO_BIN_EXE_xtask"))
            .arg("check")
            .current_dir(root)
            .output()
    };
    let clean = run()?;
    let stderr = String::from_utf8_lossy(&clean.stderr);
    assert!(clean.status.success(), "{stderr}");
    assert!(
        stderr.contains("demo.md: the first line is not a `# Name` heading"),
        "{stderr}"
    );

    fs::write(root.join("missing_header.rs"), "fn main() {}\n")?;
    assert!(
        Command::new("git")
            .current_dir(root)
            .args(["add", "missing_header.rs"])
            .status()?
            .success()
    );
    let broken = run()?;
    let stderr = String::from_utf8_lossy(&broken.stderr);
    assert_eq!(broken.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("missing_header.rs:1:"), "{stderr}");
    assert!(stderr.contains("demo.md: the first line"), "{stderr}");
    Ok(())
}
