// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use std::collections::VecDeque;
use std::collections::hash_map::RandomState;
use std::fs::{self, File};
use std::hash::BuildHasher;
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};

use lunatui_widgets::{LogBuffer, LogEntry, LogLevel};
use serde::Deserialize;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

const HISTORY: usize = 180;
const EVENTS: usize = 160;
pub(crate) const TREND_SAMPLES: usize = 20;
const MODEL_LIMIT: usize = 6;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum LogStatus {
    Following,
    Retrying,
    Missing,
    Unreadable,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub(crate) struct Usage {
    #[serde(rename = "input_tokens")]
    input: u32,
    #[serde(rename = "cached_input_tokens")]
    cached: u32,
    #[serde(rename = "output_tokens")]
    output: u32,
    #[serde(rename = "reasoning_output_tokens")]
    reasoning: u32,
    #[serde(rename = "total_tokens")]
    pub(crate) total: u32,
}

impl Usage {
    pub(crate) fn categories(self) -> [u32; 4] {
        let cached = self.cached.min(self.input);
        let reasoning = self.reasoning.min(self.output);
        [
            cached,
            self.input - cached,
            self.output - reasoning,
            reasoning,
        ]
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub(crate) struct Sample {
    pub(crate) last_token_usage: Usage,
    pub(crate) model_context_window: Option<u32>,
}

#[derive(Clone, Copy, Deserialize)]
struct TokenCount {
    #[serde(flatten)]
    sample: Sample,
    total_token_usage: Option<CumulativeUsage>,
}

#[derive(Clone, Copy, Deserialize)]
struct CumulativeUsage {
    total_tokens: u64,
}

#[derive(Clone, Copy, Deserialize)]
enum EventKind {
    #[serde(rename = "token_count")]
    Usage,
    #[serde(rename = "task_started", alias = "turn_started")]
    TurnStarted,
    #[serde(rename = "task_complete", alias = "turn_completed")]
    TurnCompleted,
    #[serde(rename = "context_compacted")]
    Compacted,
    #[serde(other)]
    Other,
}

#[derive(Clone, Copy, Deserialize)]
struct Event {
    #[serde(rename = "type")]
    kind: EventKind,
    info: Option<TokenCount>,
}

#[derive(Deserialize)]
enum RecordKind {
    #[serde(rename = "event_msg")]
    Event,
    #[serde(rename = "compacted")]
    Compacted,
    #[serde(rename = "turn_context")]
    TurnContext,
    #[serde(other)]
    Other,
}

#[derive(Deserialize)]
struct Record<'a> {
    #[serde(rename = "type")]
    kind: RecordKind,
    timestamp: &'a str,
    #[serde(borrow)]
    payload: Option<&'a serde_json::value::RawValue>,
}

#[derive(Deserialize)]
struct TurnContext<'a> {
    model: Option<&'a str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TurnUsage {
    pub(crate) number: u32,
    pub(crate) latest: u32,
    pub(crate) start: u32,
    pub(crate) samples: u32,
}

pub(crate) struct Session {
    pub(crate) sample: Option<Sample>,
    pub(crate) turn: u32,
    pub(crate) history: VecDeque<TurnUsage>,
    pub(crate) trend: VecDeque<[u32; 4]>,
    pub(crate) usage_updates: usize,
    pub(crate) generation: u64,
    pub(crate) compactions: u32,
    pub(crate) events: LogBuffer,
    compacting: bool,
    burn: VecDeque<(OffsetDateTime, u64)>,
    cumulative: Option<u64>,
    model_keys: RandomState,
    active_model: Option<u64>,
    models: Vec<(u64, u64)>,
    other_models: u64,
    unknown_model: u64,
}

impl Default for Session {
    fn default() -> Self {
        Self {
            sample: None,
            turn: 0,
            history: VecDeque::with_capacity(HISTORY),
            trend: VecDeque::with_capacity(TREND_SAMPLES),
            usage_updates: 0,
            generation: 0,
            compactions: 0,
            events: LogBuffer::new(EVENTS),
            compacting: false,
            burn: VecDeque::new(),
            cumulative: None,
            model_keys: RandomState::new(),
            active_model: None,
            models: Vec::new(),
            other_models: 0,
            unknown_model: 0,
        }
    }
}

impl Session {
    pub(crate) fn ingest(&mut self, line: &[u8]) -> bool {
        let Ok(record) = serde_json::from_slice::<Record<'_>>(line) else {
            return false;
        };
        match record.kind {
            RecordKind::Event => record
                .payload
                .and_then(|payload| serde_json::from_str::<Event>(payload.get()).ok())
                .is_some_and(|event| self.event(event, record.timestamp)),
            RecordKind::Compacted => self.event(
                Event {
                    kind: EventKind::Compacted,
                    info: None,
                },
                record.timestamp,
            ),
            RecordKind::TurnContext => {
                self.active_model = record
                    .payload
                    .and_then(|payload| serde_json::from_str::<TurnContext<'_>>(payload.get()).ok())
                    .and_then(|context| context.model)
                    .filter(|model| !model.is_empty())
                    .map(|model| self.model_keys.hash_one(model));
                false
            }
            RecordKind::Other => false,
        }
    }

    fn event(&mut self, event: Event, timestamp: &str) -> bool {
        match event.kind {
            EventKind::Usage => event.info.is_some_and(|count| self.usage(count, timestamp)),
            EventKind::TurnStarted => {
                self.turn = self.turn.saturating_add(1);
                self.log(LogLevel::Info, "Turn opened", timestamp);
                true
            }
            EventKind::TurnCompleted => {
                self.log(LogLevel::Info, "Turn completed", timestamp);
                true
            }
            EventKind::Compacted if !self.compacting => {
                self.compacting = true;
                self.compactions = self.compactions.saturating_add(1);
                self.log(LogLevel::Warn, "Context compacted", timestamp);
                true
            }
            _ => false,
        }
    }

    fn usage(&mut self, count: TokenCount, timestamp: &str) -> bool {
        let cumulative_changed = count
            .total_token_usage
            .is_some_and(|usage| self.observe_cumulative(usage.total_tokens, timestamp));
        let mut sample = count.sample;
        let previous = self.sample;
        sample.model_context_window = sample
            .model_context_window
            .filter(|limit| *limit != 0)
            .or(previous.and_then(|previous| previous.model_context_window));
        self.sample = Some(sample);
        let used = sample.last_token_usage.total;
        let number = self.turn.max(1);
        let new_turn = self.history.back().is_none_or(|last| last.number != number);
        let compacted = std::mem::take(&mut self.compacting);
        if previous == Some(sample) && !new_turn && !compacted {
            return cumulative_changed;
        }
        let previous_used = previous.map_or(used, |previous| previous.last_token_usage.total);
        if new_turn {
            if self.history.len() == HISTORY {
                self.history.pop_front();
            }
            self.history.push_back(TurnUsage {
                number,
                latest: used,
                start: previous_used,
                samples: 1,
            });
        } else if let Some(last) = self.history.back_mut() {
            last.latest = used;
            last.samples = last.samples.saturating_add(1);
        }
        if self.trend.len() == TREND_SAMPLES {
            self.trend.pop_front();
        }
        self.trend.push_back(sample.last_token_usage.categories());
        self.usage_updates = self.usage_updates.saturating_add(1);
        let delta = i64::from(used) - i64::from(previous_used);
        let message = if previous.is_some() {
            format!("{} in window ({delta:+})", Count(used))
        } else {
            format!("{} in window", Count(used))
        };
        self.log(LogLevel::Info, message, timestamp);
        true
    }

    fn observe_cumulative(&mut self, total: u64, timestamp: &str) -> bool {
        let previous = self.cumulative.replace(total);
        if previous.is_some_and(|previous| total < previous) {
            self.burn.clear();
        }
        if let Some(delta) = previous.and_then(|previous| total.checked_sub(previous)) {
            self.attribute(delta);
        }

        let mut new_time = false;
        if let Ok(timestamp) = OffsetDateTime::parse(timestamp, &Rfc3339) {
            new_time = self.burn.back().is_none_or(|(last, _)| *last < timestamp);
            if self.burn.back().is_some_and(|(last, _)| *last == timestamp) {
                self.burn.pop_back();
            }
            if self.burn.back().is_none_or(|(last, _)| *last < timestamp) {
                while self.burn.front().is_some_and(|(oldest, _)| {
                    timestamp - *oldest > time::Duration::minutes(1) || self.burn.len() >= HISTORY
                }) {
                    self.burn.pop_front();
                }
                self.burn.push_back((timestamp, total));
            }
        }
        new_time || previous != Some(total)
    }

    fn attribute(&mut self, delta: u64) {
        if delta == 0 {
            return;
        }
        let Some(key) = self.active_model else {
            self.unknown_model = self.unknown_model.saturating_add(delta);
            return;
        };
        if let Some((_, total)) = self.models.iter_mut().find(|(model, _)| *model == key) {
            *total = total.saturating_add(delta);
        } else if self.models.len() < MODEL_LIMIT {
            self.models.push((key, delta));
        } else {
            self.other_models = self.other_models.saturating_add(delta);
        }
    }

    #[expect(clippy::cast_precision_loss, reason = "rate is rounded for display")]
    pub(crate) fn burn_per_minute(&self) -> Option<f64> {
        let (first, initial) = self.burn.front()?;
        let (last, latest) = self.burn.back()?;
        let seconds = (*last - *first).as_seconds_f64();
        (seconds > 0.0).then(|| latest.saturating_sub(*initial) as f64 * 60.0 / seconds)
    }

    pub(crate) fn model_totals(&self) -> impl Iterator<Item = (String, u64)> {
        self.models
            .iter()
            .enumerate()
            .map(|(index, (_, total))| (format!("Model {}", index + 1), *total))
            .chain(
                [
                    ("Other models", self.other_models),
                    ("Unspecified", self.unknown_model),
                ]
                .into_iter()
                .filter(|(_, count)| *count > 0)
                .map(|(label, count)| (label.to_owned(), count)),
            )
    }

    fn log(&mut self, level: LogLevel, message: impl Into<String>, timestamp: &str) {
        let time = timestamp
            .get(11..19)
            .filter(|value| value.bytes().all(|b| b.is_ascii_digit() || b == b':'))
            .unwrap_or("");
        self.events
            .push(LogEntry::new(level, "", message).stamp(time));
    }
}

pub(crate) struct Count<T>(pub(crate) T);

impl<T: Copy + Into<u64>> std::fmt::Display for Count<T> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut remaining = self.0.into();
        let mut groups = [0; 6];
        let mut length = 0;
        while remaining >= 1000 {
            groups[length] = remaining % 1000;
            length += 1;
            remaining /= 1000;
        }
        write!(formatter, "{remaining}")?;
        for group in groups[..length].iter().rev() {
            write!(formatter, ",{group:03}")?;
        }
        Ok(())
    }
}

pub(crate) struct Follow {
    path: PathBuf,
    reader: BufReader<File>,
    line: Vec<u8>,
    offset: u64,
}

impl Follow {
    pub(crate) fn open(path: PathBuf) -> io::Result<Self> {
        if !fs::metadata(&path)?.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "expected a log file",
            ));
        }
        Ok(Self {
            reader: BufReader::new(File::open(&path)?),
            path,
            line: Vec::new(),
            offset: 0,
        })
    }

    pub(crate) fn read(&mut self, session: &mut Session) -> io::Result<bool> {
        let meta = fs::metadata(&self.path)?;
        if !meta.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "expected a log file",
            ));
        }
        let replaced = !same_file(&meta, &self.reader.get_ref().metadata()?);
        let mut changed = replaced || meta.len() < self.offset;
        if changed {
            self.reader = BufReader::new(File::open(&self.path)?);
            self.line.clear();
            self.offset = 0;
            *session = Session {
                generation: session.generation.wrapping_add(1),
                ..Session::default()
            };
        }
        while self.offset < meta.len() {
            let count = self.reader.read_until(b'\n', &mut self.line)?;
            if count == 0 {
                break;
            }
            self.offset += count as u64;
            if self.line.last() == Some(&b'\n') {
                changed |= session.ingest(&self.line);
                self.line.clear();
            }
        }
        Ok(changed)
    }
}

#[cfg(unix)]
fn same_file(one: &fs::Metadata, other: &fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;

    (one.dev(), one.ino()) == (other.dev(), other.ino())
}

#[cfg(not(unix))]
fn same_file(one: &fs::Metadata, other: &fs::Metadata) -> bool {
    one.created().ok() == other.created().ok()
}

pub(crate) fn newest_log(directory: &Path) -> io::Result<PathBuf> {
    let mut pending = vec![directory.to_path_buf()];
    let mut newest = None;
    while let Some(path) = pending.pop() {
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            let path = entry.path();
            if kind.is_dir() {
                pending.push(path);
            } else if kind.is_file() && path.extension().is_some_and(|ext| ext == "jsonl") {
                let modified = entry.metadata()?.modified()?;
                if newest.as_ref().is_none_or(|(old, _)| modified > *old) {
                    newest = Some((modified, path));
                }
            }
        }
    }
    newest
        .map(|(_, path)| path)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no session logs found"))
}

#[cfg(test)]
mod tests {
    use std::fs::OpenOptions;
    use std::io::Write;

    use super::*;

    const TURN: &str = r#"{"type":"event_msg","timestamp":"2026-01-01T20:00:00Z","payload":{"type":"task_started"}}"#;
    const USAGE: &str = r#"{"type":"event_msg","timestamp":"2026-01-01T20:00:01Z","payload":{"type":"token_count","info":{"last_token_usage":{"input_tokens":640,"cached_input_tokens":510,"output_tokens":32,"reasoning_output_tokens":4,"total_tokens":672},"model_context_window":1000}}}"#;
    const COMPACTED: &str = r#"{"type":"compacted","timestamp":"2026-01-01T20:00:02Z","payload":{"message":"private text"}}"#;
    const AFTER_COMPACTION: &str = r#"{"type":"event_msg","timestamp":"2026-01-01T20:00:03Z","payload":{"type":"token_count","info":{"last_token_usage":{"input_tokens":300,"cached_input_tokens":292,"output_tokens":1,"reasoning_output_tokens":0,"total_tokens":301}}}}"#;

    #[test]
    fn missing_or_unreadable_default_log_has_an_empty_dashboard() {
        use lunatui_core::{ClusterTable, Grid, Rect};
        use lunatui_motion::MotionPolicy;
        use lunatui_theme::{Theme, Variant};
        use lunatui_widgets::RenderCx;

        let session = Session::default();
        let mut presentation =
            crate::presentation::Presentation::new(&session, MotionPolicy::new(true));
        let frame = presentation.frame(std::time::Duration::ZERO);
        let theme = Theme::builtin(Variant::Dark);
        for (status, message) in [
            (LogStatus::Missing, "No local session log found."),
            (
                LogStatus::Unreadable,
                "Could not read the local session log.",
            ),
        ] {
            let mut grid = Grid::new(80, 24);
            let mut clusters = ClusterTable::new();
            crate::screen::draw(
                &mut RenderCx::new(&mut grid, &mut clusters, &theme),
                Rect::new(0, 0, 80, 24),
                &session,
                &frame,
                status,
            );
            let screen = grid.display_text(&clusters);
            assert!(screen.contains(message));
            assert!(screen.contains("tokens <path>"));
            assert!(!screen.contains("WINDOW CAPACITY"));
            assert!(!screen.contains("Burn / min"));
        }
    }

    #[test]
    fn burn_and_model_mix_use_cumulative_intervals_across_compaction() {
        let usage = |timestamp: &str, total: u64, window: u32| {
            serde_json::json!({
                "type": "event_msg",
                "timestamp": timestamp,
                "payload": {
                    "type": "token_count",
                    "info": {
                        "last_token_usage": {
                            "input_tokens": window, "cached_input_tokens": 0,
                            "output_tokens": 0, "reasoning_output_tokens": 0,
                            "total_tokens": window,
                        },
                        "total_token_usage": { "total_tokens": total },
                    },
                },
            })
            .to_string()
        };
        let context = |model: &str| {
            serde_json::json!({
                "type": "turn_context",
                "timestamp": "2026-01-01T23:59:45Z",
                "payload": { "model": model, "cwd": "/private/project" },
            })
            .to_string()
        };
        let mut session = Session::default();
        session.ingest(context("private-model-a").as_bytes());
        session.ingest(usage("2026-01-01T23:59:45Z", 1_000, 600).as_bytes());
        assert_eq!(session.burn_per_minute(), None);
        session.ingest(usage("2026-01-01T23:59:55Z", 1_150, 750).as_bytes());
        session.ingest(COMPACTED.as_bytes());
        session.ingest(context("private-model-b").as_bytes());
        session.ingest(usage("2026-01-02T00:00:15Z", 1_400, 250).as_bytes());

        assert_eq!(session.burn_per_minute(), Some(800.0));
        assert_eq!(
            session.model_totals().collect::<Vec<_>>(),
            [("Model 1".to_owned(), 150), ("Model 2".to_owned(), 250)],
        );
        session.ingest(usage("2026-01-02T00:00:30Z", 12, 12).as_bytes());
        assert_eq!(session.burn_per_minute(), None);
    }

    #[test]
    fn live_values_retarget_from_the_visible_frame_and_settle() {
        use lunatui_motion::MotionPolicy;
        use std::time::Duration;

        let mut session = Session::default();
        session.ingest(USAGE.as_bytes());
        let mut motion = crate::presentation::Presentation::new(&session, MotionPolicy::new(false));
        assert_eq!(motion.frame(Duration::ZERO).used, 0.0);
        assert_eq!(motion.frame(Duration::from_secs(1)).used, 672.0);
        assert!(!motion.wants_frame());

        session.ingest(AFTER_COMPACTION.as_bytes());
        motion.retarget(&session, Duration::from_secs(1));
        let during = Duration::from_millis(1_040);
        let visible = motion.frame(during).used;
        assert!((301.0..672.0).contains(&visible));
        assert!(motion.wants_frame());

        session.ingest(USAGE.as_bytes());
        motion.retarget(&session, during);
        assert_eq!(motion.frame(during).used, visible);
        assert_eq!(motion.frame(Duration::from_secs(2)).used, 672.0);
        assert!(!motion.wants_frame());

        let mut reduced = crate::presentation::Presentation::new(&session, MotionPolicy::new(true));
        assert_eq!(reduced.frame(Duration::ZERO).used, 672.0);
        assert!(!reduced.wants_frame());
    }

    #[test]
    fn usage_shows_non_overlapping_categories_and_keeps_the_limit() {
        let mut model = Session::default();
        assert!(model.ingest(TURN.as_bytes()));
        assert!(model.ingest(USAGE.as_bytes()));
        assert_eq!(
            model
                .sample
                .map(|sample| sample.last_token_usage.categories()),
            Some([510, 130, 28, 4])
        );
        assert!(!model.ingest(USAGE.as_bytes()));
        assert!(model.ingest(COMPACTED.as_bytes()));
        assert!(model.ingest(TURN.as_bytes()));
        assert!(model.ingest(AFTER_COMPACTION.as_bytes()));
        assert_eq!(
            model.history,
            [
                TurnUsage {
                    number: 1,
                    latest: 672,
                    start: 672,
                    samples: 1
                },
                TurnUsage {
                    number: 2,
                    latest: 301,
                    start: 672,
                    samples: 1
                },
            ]
        );
        assert_eq!(model.trend, [[510, 130, 28, 4], [292, 8, 1, 0]]);
        assert_eq!(model.compactions, 1);
        assert_eq!(
            model.sample.and_then(|sample| sample.model_context_window),
            Some(1000)
        );
        let events: Vec<_> = model
            .events
            .iter()
            .map(|entry| entry.message.as_str())
            .collect();
        assert_eq!(
            events,
            [
                "Turn opened",
                "672 in window",
                "Context compacted",
                "Turn opened",
                "301 in window (-371)"
            ],
        );
    }

    #[test]
    fn follows_partial_records_and_replaces_state_after_log_rotation() -> io::Result<()> {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("session.jsonl");
        fs::write(&path, format!("{TURN}\n"))?;
        let mut follow = Follow::open(path.clone())?;
        let mut model = Session::default();
        assert!(follow.read(&mut model)?);
        assert!(!follow.read(&mut model)?);

        let (head, tail) = USAGE.split_at(USAGE.len() / 2);
        let mut log = OpenOptions::new().append(true).open(&path)?;
        log.write_all(head.as_bytes())?;
        assert!(!follow.read(&mut model)?);
        writeln!(log, "{tail}")?;
        assert!(follow.read(&mut model)?);
        assert_eq!(model.history.front().map(|turn| turn.latest), Some(672));
        drop(log);

        let replacement = directory.path().join("next.jsonl");
        fs::write(&replacement, format!("{TURN}\n{AFTER_COMPACTION}\n"))?;
        fs::rename(replacement, path)?;
        assert!(follow.read(&mut model)?);
        assert_eq!(model.history.front().map(|turn| turn.latest), Some(301));
        assert_eq!(model.history.len(), 1);
        assert_eq!(model.trend, [[292, 8, 1, 0]]);
        assert_eq!(model.events.len(), 2);
        assert!(!follow.read(&mut model)?);

        let theme = lunatui_theme::Theme::builtin(lunatui_theme::Variant::Dark);
        let mut presentation =
            crate::presentation::Presentation::new(&model, lunatui_motion::MotionPolicy::new(true));
        let frame = presentation.frame(std::time::Duration::ZERO);
        for (width, height) in [(130, 38), (100, 22), (72, 24)] {
            let mut grid = lunatui_core::Grid::new(width, height);
            let mut clusters = lunatui_core::ClusterTable::new();
            crate::screen::draw(
                &mut lunatui_widgets::RenderCx::new(&mut grid, &mut clusters, &theme),
                lunatui_core::Rect::new(0, 0, width, height),
                &model,
                &frame,
                LogStatus::Following,
            );
            let text = grid.display_text(&clusters);
            for expected in [
                "301",
                "292",
                "WHERE TOKENS GO",
                "CONTEXT PER TURN",
                "SESSION EVENTS",
            ] {
                assert!(
                    text.contains(expected),
                    "missing {expected:?} at {width}×{height}"
                );
            }
            assert!(
                text.lines().any(|line| {
                    line.contains("Cached input")
                        && line
                            .chars()
                            .any(|ch| ('\u{2801}'..='\u{28ff}').contains(&ch))
                }),
                "cached input trend missing at {width}×{height}"
            );
            if width >= 94 {
                assert!(text.contains("RECENT TURNS"));
            }
        }
        Ok(())
    }
}
