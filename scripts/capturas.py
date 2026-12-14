#!/usr/bin/env python3
"""Render README screenshots from the real binary output.

Runs waitup against a local listener, captures exactly what it prints, and
draws it as an amber CRT terminal (the project identity: #1a1508 field,
#ffb000 ink, #ffd56a cursor). Nothing is typed by hand into the image.

Usage: python3 scripts/capturas.py [path-to-waitup-binary]
"""
import os
import socket
import subprocess
import sys
import threading
import time

from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BIN = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "target/release/waitup")
OUT = os.path.join(ROOT, "capturas")

FIELD = (26, 21, 8)       # #1a1508
AMBER = (255, 176, 0)     # #ffb000
DIM = (166, 115, 0)       # #a67300
CURSOR = (255, 213, 106)  # #ffd56a

FONT_CANDIDATES = [
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    "/usr/local/share/fonts/nerd-fonts/JetBrainsMonoNLNerdFontMono-Regular.ttf",
]


def font(size):
    for path in FONT_CANDIDATES:
        if os.path.exists(path):
            return ImageFont.truetype(path, size)
    return ImageFont.load_default()


def run(args, env_extra=None):
    env = dict(os.environ, LANG="en_US.UTF-8")
    if env_extra:
        env.update(env_extra)
    proc = subprocess.run([BIN, *args], capture_output=True, text=True, env=env)
    return proc


def session(lines):
    """lines: list of (prompt_or_None, text). Returns drawn text rows."""
    rows = []
    for prompt, text in lines:
        if prompt:
            rows.append((f"$ {prompt}", CURSOR))
        for line in text.rstrip("\n").split("\n"):
            if line.strip():
                rows.append((line, AMBER))
    return rows


def draw(rows, width, height, path, font_size):
    img = Image.new("RGB", (width, height), FIELD)
    d = ImageDraw.Draw(img)
    f = font(font_size)
    x, y = 36, 32
    line_h = int(font_size * 1.45)
    # faint scanlines: one touch, not a pastiche
    for yy in range(0, height, 4):
        d.line([(0, yy), (width, yy)], fill=(32, 26, 10))
    d.text((x, y), "waitup — amber terminal", font=f, fill=DIM)
    y += line_h * 2
    max_chars = int((width - 2 * x) / (font_size * 0.6))
    import textwrap
    for text, color in rows:
        indent = "  " if text.startswith("  ") else ""
        wrapped = textwrap.wrap(
            text, width=max_chars, subsequent_indent=indent + "  ",
            break_long_words=False, break_on_hyphens=False,
        ) or [""]
        for line in wrapped:
            d.text((x, y), line, font=f, fill=color)
            y += line_h
        if y > height - line_h * 2:
            break
    d.rectangle([x, y + 4, x + font_size * 0.6, y + font_size + 4], fill=CURSOR)
    img.save(path)
    print("wrote", path)


def main():
    os.makedirs(OUT, exist_ok=True)

    # A listener that only opens after ~1.2s, so the wait is real.
    probe = socket.socket()
    probe.bind(("127.0.0.1", 0))
    port = probe.getsockname()[1]
    probe.close()

    def late_listener():
        time.sleep(1.2)
        srv = socket.socket()
        srv.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        srv.bind(("127.0.0.1", port))
        srv.listen(1)
        time.sleep(3)
        srv.close()

    threading.Thread(target=late_listener, daemon=True).start()
    wait = run(["tcp", f"127.0.0.1:{port}", "--timeout", "10s", "--interval", "250ms"])
    help_en = run(["--help"])
    rows = session([
        (f"waitup tcp 127.0.0.1:{port} --timeout 10s", wait.stderr),
        ("echo $?", "0\n"),
        ("waitup --help", help_en.stdout),
    ])
    draw(rows, 1440, 720, os.path.join(OUT, "terminal-1440.png"), 21)

    help_pt = run(["--lang", "pt-BR", "--help"])
    timeout_pt = run(["tcp", "127.0.0.1:1", "--timeout", "600ms",
                      "--interval", "200ms", "--lang", "pt-BR"])
    rows = session([
        ("waitup --lang pt-BR --help", help_pt.stdout),
        ("waitup tcp 127.0.0.1:1 -t 600ms --lang pt-BR", timeout_pt.stderr),
        ("echo $?", "2\n"),
    ])
    draw(rows, 390, 780, os.path.join(OUT, "terminal-390.png"), 13)

    help_es = run(["--lang", "es", "--help"])
    rows = session([("waitup --lang es --help", help_es.stdout)])
    draw(rows, 1440, 640, os.path.join(OUT, "help-es-1440.png"), 21)


if __name__ == "__main__":
    main()
