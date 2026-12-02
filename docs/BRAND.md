# Pekwaab brand

## Logo and icon

- `brand/icon.svg` — the mark (forest pin, terracotta dot, winding road), transparent background.
- `brand/icon-square.svg` — rounded mark for the site/web header.
- `brand/icon-app.svg` / `brand/icon-maskable.svg` — opaque app icons and the maskable PWA icon.
- `web/scripts/render-brand.mjs` — rasterizes the official SVGs with resvg for the PWA and iOS.

Wordmark: **Pekwaab** set in Montserrat 700/800. Do not redraw the mark by hand; edit the SVG in
`brand/` and re-run the render script.

## Palette

| Token | Light | Dark |
| --- | --- | --- |
| Primary | `#1B4D3E` | `#3D997D` |
| Primary hover/dark | `#113329` | `#4DB394` |
| Accent | `#C86D44` | `#E07D52` |
| Background | `#F4F2EC` | `#0F1715` |
| Surface | `#FFFFFF` | `#182421` |
| Subtle | `#E3ECE8` | `#1F332D` |
| Text | `#182420` | `#F4F2EC` |
| Muted | `#5A6662` | `#9AA8A3` |
| Border | `#DCD8CE` | `#263833` |
| Success/Warning/Danger | `#2E7D5B` / `#D98A2B` / `#C23B3B` | `#45A87D` / `#EDA042` / `#E05555` |

## Where the tokens live

- Web: `web/src/styles/brand.css` (`@theme`), imported by `web/src/index.css`. Components keep using
  the semantic Tailwind scales (`emerald`, `indigo`, `slate`); changing the palette happens only here.
  Montserrat is loaded in `index.css` and set as `--font-sans`.
- Site: `site/style.css` CSS variables plus the same font import.
- Android: `android/.../ui/theme/Theme.kt` (`BrandForest`, `BrandTerracotta`, `BrandSand`, dark scheme)
  and `res/drawable/ic_launcher.xml` for the launcher icon.
- iOS: `ios/App/Brand.swift`, `Assets.xcassets/AccentColor.colorset` and `AppIcon.appiconset`;
  the app is tinted with `.pekwaabForest`.

## Rules

1. Never hardcode a brand hex in a component; use the token/scale.
2. Regenerate PNG icons after changing the SVGs (`cd web && node scripts/render-brand.mjs`).
3. Keep the wordmark in Montserrat 700/800; do not stretch or outline it.
4. When adding a new platform, map the same tokens instead of inventing new colors.
