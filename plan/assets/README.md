# Assets

**Annex to [`SPECs.md`](../SPECs.md).** Brand files and icons ready for the new branch. Nothing here was
copied from Waze, Organic Maps or a paid library; the icons are original drawings and the brand SVGs are
the project's own (MIT).

## Structure

```text
assets/
├─ README.md          this file
├─ brand/
│  ├─ logo.svg        horizontal lockup: brand + wordmark "Pekwaab"
│  ├─ icon.svg        transparent icon (favicon/header)
│  ├─ icon-square.svg square icon with sand background (radius 112/512)
│  ├─ icon-maskable.svg maskable icon with a safe margin
│  └─ icon-app.svg    app/store icon
└─ icons/
   ├─ README.md       semantic catalog + per-platform mapping
   ├─ preview.html    browsable gallery
   └─ *.svg           33 icons 24×24 in currentColor
```

## Brand usage

| Context | File | Note |
|---|---|---|
| Splash/PWA | `brand/icon-app.svg` | 512×512 |
| Installable icon | `brand/icon-square.svg` | rounded corners in the SVG itself |
| Android maskable | `brand/icon-maskable.svg` | safe area respected |
| Header/footer | `brand/logo.svg` | minimum height 24 px |
| Favicon | `brand/icon.svg` | works at 16–48 px |
| Store | `brand/icon-app.svg` | export a 1024×1024 PNG in the build |

**Do:** preserve the aspect ratio, use on a sand or white background, keep a clear space of 25% of the height.
**Don't:** recolor, add a shadow/outline, rotate, change the terracotta dot, apply over a busy photo
without a scrim.

Brand colors: sand `#F4F2EC`, green `#1B4D3E`, terracotta `#C86D44`. Details in
[`../DESIGN_TOKENS.md`](../DESIGN_TOKENS.md) §1.

## Icon usage

- Base size 24×24, `stroke-width: 2`, `stroke-linecap: round`, `fill: none`.
- Color via `currentColor`: the component sets `color`, the icon follows the theme.
- Decorative: `aria-hidden="true"`. Actionable: accessible name on the button, not on the SVG.
- Do not redraw per platform: use the native equivalent (Lucide/Material/SF Symbols) listed in
  [`icons/README.md`](icons/README.md) when the platform requires it.

## License and attribution

- Brand SVGs and icons in this directory: MIT, the same license as the project.
- Third-party brands (Lucide, Material Symbols, SF Symbols) are consumed via package, not vendored.
- Map data requires "© OpenStreetMap contributors" wherever it appears.
