"""Render scenes.html frame by frame and mux with the voiceover: python render.py [preview_second]"""
import pathlib
import subprocess
import sys

from playwright.sync_api import sync_playwright

HERE = pathlib.Path(__file__).parent
FPS, SECONDS = 30, 60

with sync_playwright() as p:
    page = p.chromium.launch().new_page(viewport={"width": 1920, "height": 1080})
    page.goto((HERE / "scenes.html").as_uri())
    if len(sys.argv) > 1:  # one still for checking a moment
        page.evaluate(f"render({float(sys.argv[1])})")
        page.screenshot(path=str(HERE / f"still-{sys.argv[1]}.png"))
        sys.exit()
    ff = subprocess.Popen(
        ["ffmpeg", "-y", "-loglevel", "error", "-f", "image2pipe", "-framerate", str(FPS), "-i", "-",
         "-i", str(HERE / "voiceover.mp3"), "-c:v", "libx264", "-pix_fmt", "yuv420p", "-crf", "18",
         "-c:a", "aac", "-b:a", "192k", "-t", str(SECONDS), "-movflags", "+faststart",
         str(HERE / "aegis-explainer.mp4")],
        stdin=subprocess.PIPE,
    )
    for i in range(FPS * SECONDS):
        page.evaluate(f"render({i / FPS})")
        ff.stdin.write(page.screenshot(type="png"))
    ff.stdin.close()
    sys.exit(ff.wait())
