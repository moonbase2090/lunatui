# Tokens dashboard

Build and install the dashboard from the workspace. The installed command is
`tokens` on macOS and Linux.

```sh
cargo install --path demos/tokens --locked
tokens
```

To follow a different session, pass its JSONL file as an argument or set
`TOKENS_SESSION_LOG`. The default is the newest file in the local sessions
directory.

The context chart shows the latest recorded usage for each turn. The capacity
bar and table use the most recent `token_count` event. Cached input is part of
input, and reasoning is part of output, so the table counts each token once.
Event rows show timestamps, turn and compaction events, and changes in usage.

Press `q` to quit. Use `tokens --cell` to select cell rendering or
`tokens --snapshot` to print one frame as text. With `--timing`, the app
prints the median and p95 widget draw times after it exits.
