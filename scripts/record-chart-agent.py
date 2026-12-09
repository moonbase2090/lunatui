#!/usr/bin/env python3
# Copyright (c) 2026 Moonbase 2090 LLC
# SPDX-License-Identifier: MIT
"""Record an agent reading and driving real charts, and verify every frame and the decoded GIF."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parent.parent
NAMES = ["CPU", "Requests", "Errors"]
ROLES = ["chart", "chart", "heatmap"]
ACTIONS = [["set_chart_render_mode"], ["set_chart_render_mode"],
           ["focus", "set_value", "set_chart_render_mode"]]
CPU = (2, 3, 63, 11)
REQUESTS = (2, 16, 62, 3)
ERRORS = (2, 21, 64, 13)
AGENT = (69, 3, 49, 31)
BRAILLE = range(0x2801, 0x2900)
EIGHTHS = set("▁▂▃▄▅▆▇█")


def expected(tick):
    selected = "none" if tick < 45 else "2,7" if tick < 105 else "4,3"
    cpu = "auto" if tick < 165 else "braille"
    requests = "auto" if tick < 225 else "braille"
    return selected, cpu, requests


def region(lines, area):
    x, y, width, height = area
    return "\n".join(line[x:x + width] for line in lines[y:y + height])


def probe(path):
    return json.loads(subprocess.check_output([
        "ffprobe", "-v", "error", "-select_streams", "v:0", "-count_frames",
        "-show_entries", "stream=width,height,nb_read_frames:format=duration", "-of", "json", str(path),
    ]))["streams"][0] | json.loads(subprocess.check_output([
        "ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "json", str(path),
    ]))["format"]


def frame_hashes(path, *options):
    output = subprocess.check_output([
        "ffmpeg", "-loglevel", "error", "-i", str(path), *options, "-pix_fmt", "rgb24", "-f", "framemd5", "-",
    ], text=True)
    return [line.rsplit(",", 1)[1].strip() for line in output.splitlines() if line and not line.startswith("#")]


def check_frame(tick, text, agent):
    selected, cpu, requests = expected(tick)
    controls = agent["controls"]
    assert agent["version"] == 1
    assert [c["name"] for c in controls] == NAMES, tick
    assert [c["role"] for c in controls] == ROLES, tick
    assert [c["actions"] for c in controls] == ACTIONS, tick
    modes = [c["chart_render_mode"] for c in controls]
    assert [m["requested"] for m in modes] == [cpu, requests, "auto"], (tick, modes)
    assert modes[0]["effective"] == ("braille" if cpu == "braille" else None), (tick, modes[0])
    assert modes[1]["effective"] is None and "braille" not in modes[1]["supported"], (tick, modes[1])
    heatmap = controls[2]["value"].splitlines()
    assert heatmap[0] == f"selected: {selected}", (tick, heatmap[0])
    assert "scale: 0..100" in heatmap, (tick, heatmap)
    assert controls[0]["value"].startswith("x: 0..47\ny: 0..100\nline 0 cpu: (0, "), tick
    assert controls[1]["value"].startswith("values: "), tick
    lines = text.splitlines()
    assert len(lines) == 36 and all(len(line) == 120 for line in lines), tick
    chart = region(lines, CPU)
    dots, braille = chart.count("•"), sum(ord(c) in BRAILLE for c in chart)
    if cpu == "auto":
        assert dots > 40 and braille == 0, (tick, dots, braille)
    else:
        assert dots == 0 and braille > 40, (tick, dots, braille)
    spark = region(lines, REQUESTS)
    assert sum(c in EIGHTHS for c in spark) > 100 and not any(ord(c) in BRAILLE for c in spark), tick
    panel = region(lines, AGENT)
    for control in controls:
        assert control["name"] in panel, (tick, control["name"])
    reading = next((line for line in heatmap if line.startswith("reading: ")), None)
    if selected != "none":
        assert f"Changed: selected: {selected}  {reading}" in panel, (tick, reading)
    if cpu == "braille":
        assert "> CPU set_chart_render_mode braille" in panel, tick
        assert "Changed: requested braille, effective braille" in panel, tick
    if requests == "braille":
        assert "Changed: requested braille, effective none" in panel, tick
    assert ("> Errors set_value \"2,7\"" in panel) == (tick >= 45), tick
    assert ("> Requests set_chart_render_mode braille" in panel) == (tick >= 225), tick
    return region(lines, ERRORS)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=ROOT / "docs/media/chart-agent.gif")
    parser.add_argument("--still", type=Path)
    parser.add_argument("--proof-dir", type=Path, default=ROOT / "target/chart-agent-recording")
    args = parser.parse_args()
    agg = os.environ.get("AGG", "agg")
    version = subprocess.check_output([agg, "--version"], text=True).strip()
    if version != "agg 1.9.0+lunatui.2":
        raise SystemExit("Set AGG to the pinned agg 1.9.0+lunatui.2 used by scripts/record-showcase.sh")
    proof = args.proof_dir.resolve()
    proof.mkdir(parents=True, exist_ok=True)
    subprocess.run(["cargo", "build", "--locked", "--release", "-p", "lunatui", "--example", "chart_agent"],
                   cwd=ROOT, check=True)
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    binary = target / "release/examples" / ("chart_agent.exe" if os.name == "nt" else "chart_agent")
    frames = []
    snapshots = []
    maps = {}
    for tick in range(300):
        run = lambda *flags: subprocess.check_output([str(binary), *flags, "--tick", str(tick)], cwd=ROOT)
        output = run("--snapshot", "--ansi")
        text = run("--snapshot").decode()
        agent = json.loads(run("--agent"))
        maps[tick] = check_frame(tick, text, agent)
        frames.append([round(tick / 30, 6), "o", "\x1b[0m\x1b[2J\x1b[H" + output.decode()])
        snapshots.append({"tick": tick, "snapshot": agent})
    assert maps[0] == maps[44] != maps[45] == maps[104] != maps[105] == maps[299]
    assert maps[0] != maps[105]
    cast = proof / "chart-agent.cast"
    header = {"version": 2, "width": 120, "height": 36, "timestamp": 0, "env": {"TERM": "xterm-256color"}}
    cast.write_text("\n".join(json.dumps(item, ensure_ascii=False) for item in [header, *frames]) + "\n")
    args.output.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run([agg, "--font-size", "14", "--line-height", "1.4", "--fps-cap", "30",
                    "--last-frame-duration", "3", str(cast), str(args.output)], check=True)
    assert 1000 < args.output.stat().st_size < 2_000_000
    meta = probe(args.output)
    duration = float(meta["duration"])
    hashes = frame_hashes(args.output)
    unique = len(set(hashes))
    assert 10 <= duration <= 11, duration
    assert unique >= 5, unique
    cell_w, cell_h = int(meta["width"]) / 122, int(meta["height"]) / 37

    def crop(area, time):
        x, y, width, height = area
        box = f"fps=30,crop={round(width * cell_w)}:{round(height * cell_h)}:" \
              f"{round((1 + x) * cell_w)}:{round((0.5 + y) * cell_h)}"
        return frame_hashes(args.output, "-ss", str(time), "-vf", box, "-frames:v", "1")[0]

    cpu = [crop(CPU, time) for time in [1.0, 5.3, 5.7, 9.0]]
    assert cpu[0] == cpu[1] != cpu[2] == cpu[3], cpu
    errors = [crop(ERRORS, time) for time in [1.0, 2.0, 4.0]]
    assert len(set(errors)) == 3, errors
    spark = [crop(REQUESTS, time) for time in [7.0, 8.0]]
    assert spark[0] == spark[1], spark
    still = args.still or args.output.with_suffix(".png")
    still.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(["ffmpeg", "-loglevel", "error", "-y", "-i", str(args.output), "-ss", "9.5", "-vf", "fps=30",
                    "-frames:v", "1", "-update", "1", str(still)], check=True)
    subprocess.run(["ffmpeg", "-loglevel", "error", "-y", "-i", str(args.output),
                    "-vf", "fps=9/10,scale=600:-1,tile=3x3", "-frames:v", "1", "-update", "1",
                    str(proof / "contact.png")], check=True)
    (proof / "snapshots.json").write_text(json.dumps(snapshots, indent=2) + "\n")
    manifest = {
        "source_head": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
        "source_sha256": hashlib.sha256((ROOT / "examples/chart_agent.rs").read_bytes()).hexdigest(),
        "gif_sha256": hashlib.sha256(args.output.read_bytes()).hexdigest(),
        "still_sha256": hashlib.sha256(still.read_bytes()).hexdigest(),
        "source_frames": 300, "decoded_frames": len(hashes), "unique_decoded_frames": unique,
        "decoded_duration_seconds": duration, "bytes": args.output.stat().st_size,
        "virtual_ticks": [0, 299], "width": 120, "height": 36, "theme": "dark", "renderer": version,
        "pixel_width": int(meta["width"]), "pixel_height": int(meta["height"]),
        "frame_checks": "names, roles, actions and render modes of three controls; selected cell; "
                        "dots then Braille in the CPU chart; eighths kept in the sparkline; panel text "
                        "matches the snapshot",
        "pixel_checks": "CPU plot changes once at the Braille request; heatmap shows three selections; "
                        "sparkline unchanged by its Braille request",
    }
    (proof / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print(f"PASS: {duration:.2f}s, {len(hashes)} decoded frames ({unique} unique), "
          f"{manifest['bytes']} bytes; 300 frames checked against the agent snapshot; still captured")


if __name__ == "__main__":
    main()
