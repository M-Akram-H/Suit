#!/usr/bin/env python3
"""Draws the pictures of Suit's setup program for Windows, from Suit's logo and its
typeface, Inter:

    .venv/bin/python packaging/windows/art.py

sidebar.bmp is the tall picture beside the first and the last page; header.bmp the small
one at the right of the pages between. NSIS reads only BMP files. They are drawn twice as
large as they are shown at 100 % and NSIS fits them to the page, so that they stay sharp
on the screens most people have now, set to 150 % or 200 %. Needs Pillow, which Manim
brings, so the project's .venv has it.
"""

from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
LOGO = ROOT / "docs" / "images" / "logo.png"
FONTS = ROOT / "crates" / "ui" / "assets" / "fonts"
SCALE = 2

# Suit's own colours (crates/ui/src/theme.rs): the ink of the light look, and its chrome.
INK = (0x1D, 0x1D, 0x1B)
CHROME = (0xF3, 0xF3, 0xF1)
WHITE = (0xFF, 0xFF, 0xFF)


def font(weight, size):
    return ImageFont.truetype(str(FONTS / f"Inter-{weight}.ttf"), size * SCALE)


def sidebar():
    """The suit, cut to the sidebar's height, darkening into ink at the foot, where the
    name stands."""
    width, height = 164 * SCALE, 314 * SCALE
    logo = Image.open(LOGO).convert("RGB")
    # The middle of the logo, as tall as it is, as wide as the sidebar's proportion.
    side = logo.height
    crop_width = round(side * width / height)
    left = (logo.width - crop_width) // 2
    picture = logo.crop((left, 0, left + crop_width, side)).resize((width, height), Image.LANCZOS)

    # Ink rising from the foot over the lower third, so that the name reads over it.
    shade = Image.new("L", (1, height))
    start = int(height * 0.48)
    for y in range(height):
        t = 0.0 if y < start else (y - start) / (height - start)
        shade.putpixel((0, y), round(255 * min(1.0, t * 1.35) ** 1.2))
    shade = shade.resize((width, height))
    picture = Image.composite(Image.new("RGB", (width, height), INK), picture, shade)

    draw = ImageDraw.Draw(picture)
    margin = 16 * SCALE
    name = font("SemiBold", 34)
    words = font("Regular", 11)
    foot = height - margin
    lines = ["Manim slides,", "made by clicking."]
    line_height = 15 * SCALE
    y = foot - line_height * len(lines)
    for line in lines:
        draw.text((margin, y), line, font=words, fill=(0xD8, 0xD8, 0xD4))
        y += line_height
    top = foot - line_height * len(lines) - 8 * SCALE
    draw.text((margin, top), "Suit", font=name, fill=WHITE, anchor="ls")
    return picture


def header():
    """The logo in a rounded square, on the white of the header, at its right."""
    width, height = 150 * SCALE, 57 * SCALE
    picture = Image.new("RGB", (width, height), WHITE)
    size = 41 * SCALE
    logo = Image.open(LOGO).convert("RGB").resize((size, size), Image.LANCZOS)
    mask = Image.new("L", (size * 4, size * 4), 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, size * 4 - 1, size * 4 - 1), radius=size, fill=255)
    mask = mask.resize((size, size), Image.LANCZOS)
    at = (width - size - 8 * SCALE, (height - size) // 2)
    # A soft shadow under it, as Suit's cards have.
    shadow = Image.new("L", (width, height), 0)
    shadow.paste(mask, (at[0], at[1] + SCALE), mask)
    shadow = shadow.filter(ImageFilter.GaussianBlur(2 * SCALE)).point(lambda v: v * 0.25)
    picture = Image.composite(Image.new("RGB", (width, height), CHROME), picture, shadow)
    picture.paste(logo, at, mask)
    return picture


def main():
    sidebar().save(HERE / "sidebar.bmp")
    header().save(HERE / "header.bmp")
    for name in ("sidebar.bmp", "header.bmp"):
        print("wrote", HERE / name)


if __name__ == "__main__":
    main()
