"""Writes the app's icon, the marine's helmet: icon.py assets/icon.icns (about a minute)."""

import subprocess
import sys
import tempfile
from pathlib import Path

import torch
from PIL import Image, ImageDraw, ImageFilter

import portrait

BODY = 824  # Apple's grid: a rounded square of 824 points in a canvas of 1024

if __name__ == "__main__":
    with torch.no_grad():
        face = Image.fromarray(portrait.render(portrait.looks()[0], (BODY, BODY * 5 // 4), 2)).crop((0, 20, BODY, BODY + 20))
    mask = Image.new("L", (BODY * 4, BODY * 4))
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, BODY * 4 - 1, BODY * 4 - 1), 185 * 4, fill=255)
    mask = mask.resize((BODY, BODY), Image.Resampling.LANCZOS)
    shadow, body = Image.new("RGBA", (1024, 1024)), Image.new("RGBA", (1024, 1024))
    shadow.paste((0, 0, 0, 110), (100, 112), mask)
    body.paste(face, (100, 100), mask)
    icon = Image.alpha_composite(shadow.filter(ImageFilter.GaussianBlur(12)), body)
    with tempfile.TemporaryDirectory(suffix=".iconset") as folder:
        for size in (16, 32, 128, 256, 512):
            icon.resize((size, size), Image.Resampling.LANCZOS).save(Path(folder) / f"icon_{size}x{size}.png")
            icon.resize((size * 2, size * 2), Image.Resampling.LANCZOS).save(Path(folder) / f"icon_{size}x{size}@2x.png")
        subprocess.run(["iconutil", "-c", "icns", folder, "-o", sys.argv[1]], check=True)
