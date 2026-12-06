#!/usr/bin/env python3
"""Draws the pictures of Suit for Macs, from Suit's logo and its typeface, Inter:

    .venv/bin/python packaging/macos/art.py

suit.icns is the icon of Suit.app: the logo cut to the rounded square every Mac icon
has, a little smaller than the picture with a shadow under it, as Apple's grid for icons
wants it, at every size the Finder and the Dock ask for. background.png (and
background@2x.png, for Retina screens) is the window of Suit's disk image: Suit on the
left, the Applications folder on the right, and an arrow from one to the other. Needs
Pillow, which Manim brings, so the project's .venv has it.
"""

from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
LOGO = ROOT / "docs" / "images" / "logo.png"
FONTS = ROOT / "crates" / "ui" / "assets" / "fonts"

# Suit's own colours (crates/ui/src/theme.rs): the light look's chrome, ink and accent.
CHROME = (0xF3, 0xF3, 0xF1)
INK = (0x1D, 0x1D, 0x1B)
WEAK = (0x6B, 0x6B, 0x66)
ACCENT = (0x2F, 0x7F, 0xCF)

# The disk image's window, in points, and where the two icons stand in it (their middles).
# dmg-settings.py places them there.
WINDOW = (640, 400)
SUIT_AT = (170, 214)
APPLICATIONS_AT = (470, 214)
ICON = 128


def squircle(size, scale=4):
    """The shape of a Mac icon: a square with corners that curve continuously into the
    sides (a superellipse), drawn large and made smaller, for soft edges."""
    big = size * scale
    mask = Image.new("L", (big, big), 0)
    half = big / 2
    exponent = 5.0
    points = []
    steps = 720
    import math

    for step in range(steps):
        angle = 2 * math.pi * step / steps
        c, s = math.cos(angle), math.sin(angle)
        x = half + half * math.copysign(abs(c) ** (2 / exponent), c)
        y = half + half * math.copysign(abs(s) ** (2 / exponent), s)
        points.append((x, y))
    ImageDraw.Draw(mask).polygon(points, fill=255)
    return mask.resize((size, size), Image.LANCZOS)


def icon(size=1024):
    """The icon on Apple's grid: the shape 824 of 1024 wide, centred, a little high, with a
    soft shadow under it."""
    body = round(size * 824 / 1024)
    at = ((size - body) // 2, round(size * 92 / 1024))
    logo = Image.open(LOGO).convert("RGBA")
    # The logo has rounded corners of its own: its middle, cut square, fills the shape.
    inset = round(logo.width * 0.035)
    logo = logo.crop((inset, inset, logo.width - inset, logo.height - inset))
    logo = logo.resize((body, body), Image.LANCZOS)
    mask = squircle(body)
    picture = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    shadow = Image.new("L", (size, size), 0)
    shadow.paste(mask, (at[0], at[1] + round(size * 12 / 1024)))
    shadow = shadow.filter(ImageFilter.GaussianBlur(size * 14 / 1024)).point(lambda v: v * 0.3)
    picture.putalpha(shadow)
    shape = Image.new("RGBA", (body, body), (0, 0, 0, 0))
    shape.paste(logo, (0, 0))
    shape.putalpha(ImageChops.multiply(mask, logo.getchannel("A")))
    picture.alpha_composite(shape, at)
    return picture


def background(scale):
    """The disk image's window: its title at the top, and an arrow between the icons."""
    width, height = WINDOW[0] * scale, WINDOW[1] * scale
    picture = Image.new("RGB", (width, height), CHROME)
    draw = ImageDraw.Draw(picture)
    title = ImageFont.truetype(str(FONTS / "Inter-SemiBold.ttf"), 22 * scale)
    words = ImageFont.truetype(str(FONTS / "Inter-Regular.ttf"), 13 * scale)
    middle = width // 2
    draw.text((middle, 58 * scale), "Install Suit", font=title, fill=INK, anchor="ms")
    draw.text(
        (middle, 84 * scale),
        "Drag Suit into the Applications folder.",
        font=words,
        fill=WEAK,
        anchor="ms",
    )
    # The arrow, between the icons, at their height.
    y = SUIT_AT[1] * scale
    start = (SUIT_AT[0] + ICON // 2 + 34) * scale
    end = (APPLICATIONS_AT[0] - ICON // 2 - 34) * scale
    line = max(2, round(2.5 * scale))
    draw.line((start, y, end - 6 * scale, y), fill=ACCENT, width=line)
    head = 9 * scale
    draw.polygon(
        [(end, y), (end - head * 1.4, y - head), (end - head * 1.4, y + head)],
        fill=ACCENT,
    )
    draw.text(
        (middle, (height - 30 * scale)),
        "Then open Suit from your Applications folder.",
        font=words,
        fill=WEAK,
        anchor="ms",
    )
    return picture


def main():
    big = icon(1024)
    sizes = [(16, 16), (32, 32), (64, 64), (128, 128), (256, 256), (512, 512), (1024, 1024)]
    big.save(HERE / "suit.icns", sizes=sizes)
    background(1).save(HERE / "background.png")
    background(2).save(HERE / "background@2x.png")
    for name in ("suit.icns", "background.png", "background@2x.png"):
        print("wrote", HERE / name)


if __name__ == "__main__":
    main()
