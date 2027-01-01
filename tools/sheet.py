"""Write contact sheets of a WAD's textures, flats or sprites for inspection."""

import argparse
from pathlib import Path

import numpy as np
from PIL import Image as Pil, ImageDraw

from wad import Image, Wad


def to_rgba(image: Image, palette: np.ndarray) -> Pil.Image:
    return Pil.fromarray(np.dstack([palette[image.index], image.alpha.astype(np.uint8) * 255]), "RGBA")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("wad")
    parser.add_argument("kind", choices=["textures", "flats", "sprites"])
    parser.add_argument("out")
    parser.add_argument("--width", type=int, default=1800)
    args = parser.parse_args()
    wad = Wad(args.wad)
    images = getattr(wad, args.kind)()
    print(len(images), " ".join(f"{i.name}:{i.index.shape[1]}x{i.index.shape[0]}" for i in images))
    sheet = Pil.new("RGBA", (args.width, 8000), (40, 40, 48, 255))
    draw = ImageDraw.Draw(sheet)
    x = y = row = 0
    for image in images:
        pic = to_rgba(image, wad.palette)
        if x + pic.width > args.width:
            x, y, row = 0, y + row + 4, 0
        sheet.paste(pic, (x, y + 11), pic)
        draw.text((x, y), image.name, fill="white")
        x += max(pic.width, 52) + 4
        row = max(row, pic.height + 11)
    Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    sheet.crop((0, 0, args.width, y + row)).convert("RGB").save(args.out)


if __name__ == "__main__":
    main()
