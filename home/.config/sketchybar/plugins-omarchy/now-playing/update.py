#!/usr/bin/python3
import json
from pathlib import Path
import subprocess
import sys

MEDIA = Path("/opt/homebrew/bin/media-control")
BAR = "/opt/homebrew/bin/sketchybar"


def run(*args):
    return subprocess.run(args, capture_output=True, text=True, timeout=4, check=True).stdout


def show():
    try:
        track = json.loads(run(MEDIA, "get", "--no-artwork"))
    except (OSError, ValueError, subprocess.SubprocessError):
        track = None

    if not isinstance(track, dict):
        track = {}
    title = " ".join(str(track.get("title") or "").split())
    if not title:
        run(BAR, "--set", "now_playing", "drawing=off")
        return

    artist = " ".join(str(track.get("artist") or "").split())
    label = f"{title} · {artist}" if artist else title
    if len(label) > 29:
        label = label[:28].rstrip() + "…"
    icon = "▶" if track.get("playing") else "Ⅱ"
    run(BAR, "--set", "now_playing", "drawing=on", f"icon={icon}", f"label={label}")


if __name__ == "__main__":
    try:
        if sys.argv[1:] == ["--toggle"]:
            run(MEDIA, "toggle-play-pause")
        show()
    except (OSError, subprocess.SubprocessError):
        sys.exit(1)
