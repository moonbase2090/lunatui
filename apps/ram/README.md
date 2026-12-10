# Memory dashboard

`ram` is a live view of this machine's memory. It samples the system twice a second and shows
how much is in use, which apps hold it, how total use moved over the last 20 seconds, and when an
app grew or the load level changed.

```sh
cargo install --path apps/ram --locked
ram
```

Use ↑ and ↓ (or `k` and `j`) to select an app and `q` to quit. The inspect block under the table
describes the selected app: its process count, its largest process and how it moved over the last
four seconds.

On macOS the totals come from `sysctl` and `vm_stat`, counting app memory, wired memory and
compressed memory as used. On Linux they come from `/proc/meminfo`. Each app's figure is the
resident size of its processes from `ps`, grouped by application bundle, so memory two processes
share is counted in both. `system` is whatever used memory the apps do not account for. Load is
`nominal` below 85 percent of memory, `high` from 85 and `crit` from 95.

Use `ram --no-machine` to leave the machine class (`mac`, `macbook pro`) out of the header, for a recording or a screenshot. Use `ram --cell` to draw with terminal cells only, `ram --snapshot` to print one frame as text and
`ram --timing` to print the median and 95th percentile app-side draw time after quitting. The
timing covers preparing and drawing a frame, not terminal encoding or presentation.
