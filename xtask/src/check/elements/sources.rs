// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::Path;

use regex::Regex;
use syn::{ImplItem, Item, Type, Visibility};

use super::Rules;

pub(super) fn check(
    root: &Path,
    rules: &Rules,
    source: &str,
    spans: &BTreeSet<&str>,
    problems: &mut Vec<String>,
) -> io::Result<()> {
    let mut sources: Vec<(&str, Vec<&str>)> = Vec::new();
    for span in rules
        .span
        .captures_iter(source)
        .filter_map(|c| c.get(1))
        .map(|m| m.as_str())
    {
        if Path::new(span).extension().is_some_and(|ext| ext == "rs") {
            sources.push((span, Vec::new()));
        } else if let Some((_, types)) = sources.last_mut() {
            types.push(span);
        }
    }
    if sources.is_empty() {
        problems.push("Facts row `Source` names no `.rs` file".into());
    }
    let names: BTreeSet<_> = spans
        .iter()
        .map(|s| s.rsplit("::").next().unwrap_or(s))
        .collect();
    for (path, types) in sources {
        let file = root.join(path);
        if !file.is_file() {
            problems.push(format!("Source `{path}` does not exist"));
            continue;
        }
        let code = fs::read_to_string(file)?;
        let methods = if types.is_empty() {
            rules
                .public_fn
                .captures_iter(&code)
                .map(|c| c[1].to_owned())
                .collect()
        } else {
            let (matched, methods) = inherent_methods(&code, &types)?;
            if !matched {
                problems.push(format!("Source `{path}` has no impl block for {types:?}"));
            }
            methods
        };
        for method in methods {
            if !names.contains(method.as_str()) {
                problems.push(format!(
                    "public fn `{method}` of `{path}` is not on the page"
                ));
            }
        }
    }
    Ok(())
}

fn inherent_methods(code: &str, types: &[&str]) -> io::Result<(bool, BTreeSet<String>)> {
    let file = syn::parse_file(code).map_err(io::Error::other)?;
    let mut matched = false;
    let mut methods = BTreeSet::new();
    for item in file.items {
        let Item::Impl(block) = item else { continue };
        let Type::Path(ty) = *block.self_ty else {
            continue;
        };
        if block.trait_.is_some()
            || !ty
                .path
                .segments
                .last()
                .is_some_and(|s| types.contains(&s.ident.to_string().as_str()))
        {
            continue;
        }
        matched = true;
        for item in block.items {
            if let ImplItem::Fn(method) = item
                && matches!(method.vis, Visibility::Public(_))
            {
                methods.insert(method.sig.ident.to_string());
            }
        }
    }
    Ok((matched, methods))
}

pub(super) fn coverage(root: &Path, named: &BTreeSet<String>) -> io::Result<Vec<String>> {
    let declared = Regex::new(r"(?m)^pub (?:struct|enum) (\w+)").map_err(io::Error::other)?;
    let widget = Regex::new(r"(?m)^impl(?:<[^>]*>)?\s+(?:Widget|StatefulWidget)(?:<[^>]*>)?\s+for\s+&?(?:'\w+\s+)?(?:mut\s+)?(\w+)").map_err(io::Error::other)?;
    let mut types = BTreeSet::new();
    let mut impls = BTreeSet::new();
    let mut dirs = vec![root.join("lunatui-widgets/src")];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if entry.file_type()?.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                let code = fs::read_to_string(path)?;
                types.extend(declared.captures_iter(&code).map(|c| c[1].to_owned()));
                impls.extend(widget.captures_iter(&code).map(|c| c[1].to_owned()));
            }
        }
    }
    let exemptions = ["Block", "NamedControl"];
    let mut problems = Vec::new();
    for name in types.intersection(&impls) {
        if !named.contains(name) && !exemptions.contains(&name.as_str()) {
            problems.push(format!("public widget `{name}` has no element page: add one, or name it in the Type row of an existing page"));
        }
    }
    for name in exemptions {
        if !types.contains(name) || !impls.contains(name) {
            problems.push(format!(
                "exemption `{name}` is not a public widget any more: remove it"
            ));
        }
    }
    Ok(problems)
}
