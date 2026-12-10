// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use std::collections::HashMap;
use std::io;
use std::process::Command;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AppUse {
    pub(crate) name: String,
    pub(crate) bytes: u64,
    pub(crate) processes: u32,
    pub(crate) largest: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Reading {
    pub(crate) total: u64,
    pub(crate) used: u64,
    pub(crate) apps: Vec<AppUse>,
}

#[cfg(any(test, target_os = "macos"))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Pages {
    pub(crate) size: u64,
    pub(crate) wired: u64,
    pub(crate) anonymous: u64,
    pub(crate) purgeable: u64,
    pub(crate) compressor: u64,
}

#[cfg(any(test, target_os = "macos"))]
impl Pages {
    pub(crate) fn used_bytes(self) -> u64 {
        (self.anonymous.saturating_sub(self.purgeable) + self.wired + self.compressor) * self.size
    }
}

#[cfg(any(test, target_os = "macos"))]
fn number(line: &str) -> Option<u64> {
    line.rsplit(':')
        .next()?
        .trim()
        .trim_end_matches('.')
        .parse()
        .ok()
}

#[cfg(any(test, target_os = "macos"))]
pub(crate) fn parse_vm_stat(text: &str) -> Option<Pages> {
    let mut pages = Pages::default();
    let first = text.lines().next()?;
    pages.size = first
        .split("page size of ")
        .nth(1)?
        .split_whitespace()
        .next()?
        .parse()
        .ok()?;
    let mut seen = 0;
    for line in text.lines().skip(1) {
        let field = if line.starts_with("Pages wired down") {
            &mut pages.wired
        } else if line.starts_with("Anonymous pages") {
            &mut pages.anonymous
        } else if line.starts_with("Pages purgeable") {
            &mut pages.purgeable
        } else if line.starts_with("Pages occupied by compressor") {
            &mut pages.compressor
        } else {
            continue;
        };
        *field = number(line)?;
        seen += 1;
    }
    (seen == 4).then_some(pages)
}

#[cfg(any(test, not(target_os = "macos")))]
pub(crate) fn parse_meminfo(text: &str) -> Option<(u64, u64)> {
    let kib = |key: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(key))
            .and_then(|rest| rest.trim_start_matches(':').split_whitespace().next())
            .and_then(|value| value.parse::<u64>().ok())
    };
    let total = kib("MemTotal")? * 1024;
    let available = kib("MemAvailable")? * 1024;
    Some((total, total.saturating_sub(available)))
}

fn bundle_name(command: &str) -> Option<&str> {
    let end = command
        .find(".app/")
        .or_else(|| command.strip_suffix(".app").map(str::len))?;
    let start = command[..end].rfind('/').map_or(0, |at| at + 1);
    Some(&command[start..end])
}

pub(crate) fn app_name(command: &str) -> String {
    if let Some(name) = bundle_name(command) {
        return name.to_owned();
    }
    let base = command.rsplit('/').next().unwrap_or(command);
    let base = base.trim_start_matches('-');
    let parts: Vec<&str> = base.split('.').collect();
    if parts.len() >= 3 && matches!(parts[0], "com" | "org" | "io" | "net") {
        return parts[2].to_owned();
    }
    base.to_owned()
}

pub(crate) fn parse_ps(text: &str) -> Vec<AppUse> {
    let mut apps: HashMap<String, AppUse> = HashMap::new();
    for line in text.lines() {
        let line = line.trim_start();
        let Some((rss, command)) = line.split_once(char::is_whitespace) else {
            continue;
        };
        let Ok(kib) = rss.parse::<u64>() else {
            continue;
        };
        let command = command.trim();
        if kib == 0 || command.is_empty() {
            continue;
        }
        let bytes = kib * 1024;
        let entry = apps
            .entry(app_name(command))
            .or_insert_with_key(|name| AppUse {
                name: name.clone(),
                bytes: 0,
                processes: 0,
                largest: 0,
            });
        entry.bytes += bytes;
        entry.processes += 1;
        entry.largest = entry.largest.max(bytes);
    }
    let mut apps: Vec<AppUse> = apps.into_values().collect();
    apps.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.name.cmp(&b.name)));
    apps
}

fn run(program: &str, args: &[&str]) -> io::Result<String> {
    let output = Command::new(program).args(args).output()?;
    if !output.status.success() {
        return Err(io::Error::other(format!("{program} failed")));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

pub(crate) fn read() -> io::Result<Reading> {
    let (total, used) = system()?;
    let apps = parse_ps(&run("ps", &["-axo", "rss=,comm="])?);
    Ok(Reading { total, used, apps })
}

#[cfg(target_os = "macos")]
fn system() -> io::Result<(u64, u64)> {
    let total = run("sysctl", &["-n", "hw.memsize"])?
        .trim()
        .parse()
        .map_err(|_| io::Error::other("unreadable hw.memsize"))?;
    let pages = parse_vm_stat(&run("vm_stat", &[])?)
        .ok_or_else(|| io::Error::other("unreadable vm_stat"))?;
    Ok((total, pages.used_bytes().min(total)))
}

#[cfg(not(target_os = "macos"))]
fn system() -> io::Result<(u64, u64)> {
    let text = std::fs::read_to_string("/proc/meminfo")?;
    parse_meminfo(&text).ok_or_else(|| io::Error::other("unreadable /proc/meminfo"))
}

#[cfg(target_os = "macos")]
pub(crate) fn machine() -> String {
    let model = run("sysctl", &["-n", "hw.model"]).unwrap_or_default();
    let model = model.trim();
    if model.starts_with("MacBookPro") {
        "macbook pro".to_owned()
    } else if model.starts_with("MacBookAir") {
        "macbook air".to_owned()
    } else if model.starts_with("Macmini") {
        "mac mini".to_owned()
    } else if model.starts_with("iMac") {
        "imac".to_owned()
    } else {
        "mac".to_owned()
    }
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn machine() -> String {
    "linux".to_owned()
}

pub(crate) fn utc_offset_seconds() -> i64 {
    let Ok(text) = run("date", &["+%z"]) else {
        return 0;
    };
    let text = text.trim();
    let sign = if text.starts_with('-') { -1 } else { 1 };
    let digits = text.trim_start_matches(['+', '-']);
    let (hours, minutes) = (digits.get(0..2), digits.get(2..4));
    let parse = |part: Option<&str>| part.and_then(|part| part.parse::<i64>().ok()).unwrap_or(0);
    sign * (parse(hours) * 3600 + parse(minutes) * 60)
}
