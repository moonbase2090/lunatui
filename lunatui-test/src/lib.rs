// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

mod clock;
mod fuzz;
mod interact;
#[cfg(feature = "look")]
mod look;
mod oracle;
mod snapshot;

pub use clock::Clock;
pub use fuzz::{fuzz_bytes, fuzz_campaign};
pub use interact::{Component, Harness, parse_key};
#[cfg(feature = "look")]
pub use look::{LOOK_PROFILES, look_sections, palette_fingerprint, prepared_theme};
pub use oracle::{Oracle, OracleFailure, apply_diff, diff_matches};
pub use snapshot::{BLESS_VAR, assert_golden, styled_runs, styled_snapshot};
