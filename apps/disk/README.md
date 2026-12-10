# Disk inventory

`disk` is an interactive inventory of allocated file space. It scans your home directory in the
background and updates both rankings as it finds files. The bar shows how the space found so far
is distributed among folders. Each folder's sparkline shows allocated bytes found in 200 ms
intervals. The file table shows the time each file was found, measured from the start of the scan.

```sh
cargo install --path apps/disk --locked
disk
```

Pass a directory to scan a different root. Use ↑ and ↓ to select a folder, Enter to open it,
Esc or Backspace to return to its parent, and q to quit. Navigation uses the completed scan in memory.

The scan counts allocated file blocks on macOS and Linux. It skips symlinks and counts a hard-linked
file once. The scan status shows the number of unreadable entries when there are any.

Set `LUNATUI_REDUCED_MOTION=1` to show scan updates without animated transitions.

Use `disk --cell` to skip the terminal graphics probe and draw with terminal cells only, as `ram --cell` does.

Use `disk --metrics` to print the scan duration and app render timing after quitting. The frame
sample includes app-side preparation and widget drawing while scanning. Terminal encoding,
transport, and presentation happen outside that measurement. The slot count reports how many
60 fps clock slots the app missed between successive scan frames.
