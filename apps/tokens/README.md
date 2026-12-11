# Tokens dashboard

Build and install the dashboard from the workspace. The installed command is
`tokens` on macOS and Linux.

```sh
cargo install --path apps/tokens --locked
tokens
```

To follow a different session, pass its JSONL file as an argument or set
`TOKENS_SESSION_LOG`. The default is the newest file in the local sessions
directory. When the dashboard cannot find or read a local log, it shows a
message with the command to open a log file.

The capacity bar and category table use the most recent `token_count` event.
Cached input is part of input, and reasoning is part of output, so the table
counts each token once. Each category shows a sparkline of its most recent
20 usage updates and the change since the previous update.

Burn per minute uses cumulative token counts and the elapsed time between
log records in the latest observed minute. On wider terminals, multiple
models appear in the session mix as numbered labels. The mix uses observed
changes in cumulative totals and labels usage without model metadata as
Unspecified.

The chart shows the latest usage for each visible turn and scales to those
values. Recent turns show the net usage change and the number of updates.
The event log shows timestamps, turn and compaction events, and usage changes.

Set `LUNATUI_REDUCED_MOTION=1` for immediate panel and value updates.
Press `q` to quit. Use `tokens --cell` to select cell rendering or
`tokens --snapshot` to print one frame as text. With `--timing`, the app
prints the median and p95 widget draw times after it exits.
