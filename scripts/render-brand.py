#!/usr/bin/env python3
"""Renders the raster Pekwaab icons used by the PWA and the iOS app."""
from pathlib import Path
from PIL import Image, ImageDraw

FOREST = (27, 77, 62)
TERRACOTTA = (200, 109, 68)
SAND = (244, 242, 236)

def cubic(p0, p1, p2, p3, steps=40):
    points = []
    for i in range(steps + 1):
        t = i / steps
        x = (1 - t) ** 3 * p0[0] + 3 * (1 - t) ** 2 * t * p1[0] + 3 * (1 - t) * t * t * p2[0] + t ** 3 * p3[0]
        y = (1 - t) ** 3 * p0[1] + 3 * (1 - t) ** 2 * t * p1[1] + 3 * (1 - t) * t * t * p2[1] + t ** 3 * p3[1]
        points.append((x, y))
    return points

def render(size, path, rounded=True):
    scale = 4
    canvas = size * scale
    image = Image.new("RGBA", (canvas, canvas), (0, 0, 0, 0))
    draw = ImageDraw.Draw(image)
    radius = int(canvas * 0.22) if rounded else 0
    draw.rounded_rectangle([0, 0, canvas - 1, canvas - 1], radius=radius, fill=SAND)
    # Icon viewBox is 240x280; fit with padding.
    pad = canvas * 0.11
    s = (canvas - 2 * pad) / 280
    ox = (canvas - 240 * s) / 2
    oy = pad
    def p(x, y):
        return (ox + x * s, oy + y * s)
    # Pin ring (thick arc) and legs.
    ring = [p(71, 52), p(199, 180)]
    width = int(26 * s)
    draw.arc(ring, start=200, end=340, fill=FOREST, width=width)
    draw.line([p(88, 114), p(103, 145)], fill=FOREST, width=width, joint="curve")
    draw.line([p(182, 118), p(154, 156)], fill=FOREST, width=width, joint="curve")
    draw.line([p(154, 156), p(138, 153)], fill=FOREST, width=width, joint="curve")
    # Terracotta dot.
    cx, cy, r = 135, 78, 27
    draw.ellipse([p(cx - r, cy - r), p(cx + r, cy + r)], fill=TERRACOTTA)
    # Curved trail.
    segments = [
        ((122, 116), (78, 124), (42, 132), (42, 154)),
        ((42, 154), (42, 178), (86, 184), (124, 192)),
        ((124, 192), (146, 197), (152, 206), (142, 217)),
        ((142, 217), (128, 232), (78, 248), (36, 266)),
    ]
    points = []
    for seg in segments:
        points.extend(cubic(*seg))
    points.append((146, 266))
    points.extend(cubic((146, 266), (184, 242), (202, 224), (202, 204)))
    points.extend(cubic((202, 204), (202, 176), (158, 170), (114, 162)))
    points.extend(cubic((114, 162), (86, 157), (72, 152), (72, 145)))
    points.extend(cubic((72, 145), (72, 136), (98, 130), (124, 122)))
    points.extend(cubic((124, 122), (128, 120), (127, 115), (122, 116)))
    draw.line([p(x, y) for x, y in points], fill=FOREST, width=int(17 * s), joint="curve")
    for x, y in points:
        r = int(8.5 * s)
        draw.ellipse([p(x - 8.5, y - 8.5), p(x + 8.5, y + 8.5)], fill=FOREST)
    image = image.resize((size, size), Image.LANCZOS)
    image.save(path)

root = Path(__file__).resolve().parent.parent
for size, name in [(192, "icon-192.png"), (512, "icon-512.png"), (512, "icon-maskable-512.png"), (180, "apple-touch-icon.png")]:
    render(size, root / "web" / "public" / name)
ios_dir = root / "ios" / "App" / "Resources" / "Assets.xcassets" / "AppIcon.appiconset"
ios_dir.mkdir(parents=True, exist_ok=True)
render(1024, ios_dir / "AppIcon-1024.png")
print("brand icons rendered")
