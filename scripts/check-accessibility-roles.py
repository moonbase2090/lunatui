#!/usr/bin/env python3
# Copyright (c) 2026 Moonbase 2090 LLC
# SPDX-License-Identifier: MIT
"""Run the headless role-export example and verify both real JSON snapshots."""
from pathlib import Path
import json
import subprocess

ROOT = Path(__file__).resolve().parent.parent
result = subprocess.run([
    "cargo", "run", "--quiet", "--locked", "-p", "lunatui-runtime",
    "--no-default-features", "--features", "app", "--example", "accessibility_roles",
], cwd=ROOT, capture_output=True, text=True, check=True)
snapshots = [json.loads(line) for line in result.stdout.splitlines()]
expected = [
    {"version": 2, "regions": [
        {"id": 1, "role": "button", "name": "Save", "disabled": False, "layer": None, "area": {"x": 1, "y": 1, "width": 8, "height": 1}, "z": 0, "focused": True},
        {"id": 2, "role": "text_input", "name": "Email", "disabled": False, "layer": None, "area": {"x": 1, "y": 3, "width": 20, "height": 1}, "z": 0, "focused": False},
        {"id": 3, "role": "text", "name": "Uptime", "disabled": False, "layer": None, "area": {"x": 1, "y": 6, "width": 12, "height": 3}, "z": 0, "focused": False},
        {"id": 4, "role": "meter", "name": "Disk", "disabled": False, "layer": None, "area": {"x": 1, "y": 10, "width": 20, "height": 1}, "z": 0, "focused": False},
        {"id": 5, "role": "log", "name": "Build log", "disabled": False, "layer": None, "area": {"x": 1, "y": 12, "width": 40, "height": 5}, "z": 0, "focused": False},
        {"id": 6, "role": "table", "name": "Results", "disabled": False, "layer": None, "area": {"x": 1, "y": 18, "width": 40, "height": 5}, "z": 0, "focused": False},
    ]},
    {"version": 2, "regions": [
        {"id": 1, "role": "button", "name": "Save", "disabled": False, "layer": None, "area": {"x": 1, "y": 1, "width": 8, "height": 1}, "z": 0, "focused": False},
        {"id": 2, "role": "text_input", "name": "Email", "disabled": False, "layer": None, "area": {"x": 1, "y": 3, "width": 20, "height": 1}, "z": 0, "focused": True},
        {"id": 3, "role": "text", "name": "Uptime", "disabled": False, "layer": None, "area": {"x": 1, "y": 6, "width": 12, "height": 3}, "z": 0, "focused": False},
        {"id": 4, "role": "meter", "name": "Disk", "disabled": False, "layer": None, "area": {"x": 1, "y": 10, "width": 20, "height": 1}, "z": 0, "focused": False},
        {"id": 5, "role": "log", "name": "Build log", "disabled": False, "layer": None, "area": {"x": 1, "y": 12, "width": 40, "height": 5}, "z": 0, "focused": False},
        {"id": 6, "role": "table", "name": "Results", "disabled": False, "layer": None, "area": {"x": 1, "y": 18, "width": 40, "height": 5}, "z": 0, "focused": False},
    ]},
]
for snapshot in snapshots:
    text = json.dumps(snapshot)
    for private in ("12:04", '"now"', '"offset"', '"total"'):
        if private in text:
            raise SystemExit(f"The export leaked {private}: {text}")
if snapshots != expected:
    raise SystemExit(f"Unexpected accessibility snapshots: {snapshots!r}")
print(result.stdout, end="")
print("PASS: two valid version-2 snapshots preserve names/roles/geometry, follow Tab focus and leave out values, readings and scroll positions")
