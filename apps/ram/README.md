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

`ram` runs on macOS and Linux. On any other system it exits at once with a message saying so.

On macOS the totals come from `sysctl` and `vm_stat`, counting app memory, wired memory and
compressed memory as used. On Linux they come from `/proc/meminfo`. Each app's figure is the
resident size of its processes from `ps`, grouped by application bundle, so memory two processes
share is counted in both. `system` is whatever used memory the apps do not account for. Load is
`nominal` below 85 percent of memory, `high` from 85 and `crit` from 95.

The screen opens with a staggered reveal: each band wipes in and fades up one after another, then the
rows. After that every number and bar glides to its new value over about half a second, rows
change places where their values cross, the colour ramp drifts slowly through the usage bar and the
sparklines, and the total chart and sparklines slide between samples. Memory is sampled on a
background thread so a slow `ps` never drops a frame. Set `LUNATUI_REDUCED_MOTION=1` to skip the
motion and show each sample at once.

Use `ram --no-machine` to leave the machine class (`mac`, `macbook pro`) out of the header, for a recording or a screenshot. Use `ram --cell` to draw with terminal cells only, `ram --snapshot` to print one frame as text and
`ram --timing` to print the median and 95th percentile app-side draw time after quitting. The
timing covers preparing and drawing a frame, not terminal encoding or presentation.
