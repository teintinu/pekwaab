import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { defineConfig, type Plugin } from 'vite';
import { VitePWA, type ManifestOptions } from 'vite-plugin-pwa';
import { DICTIONARIES } from './src/i18n/catalog';
import { LANGUAGES, type Language } from './src/i18n/languages';

const ICONS = [
  {
    src: '/icon-192.png',
    sizes: '192x192',
    type: 'image/png',
    purpose: 'any',
  },
  {
    src: '/icon-512.png',
    sizes: '512x512',
    type: 'image/png',
    purpose: 'any',
  },
  {
    src: '/icon-maskable-512.png',
    sizes: '512x512',
    type: 'image/png',
    purpose: 'maskable',
  },
  {
    src: '/icon.svg',
    sizes: 'any',
    type: 'image/svg+xml',
    purpose: 'any',
  },
];

function buildManifest(language: Language): Partial<ManifestOptions> {
  return {
    id: '/',
    name: 'Pekwaab',
    short_name: 'Pekwaab',
    description: DICTIONARIES[language]['app.description'],
    lang: language,
    start_url: '/',
    scope: '/',
    display: 'standalone',
    orientation: 'any',
    theme_color: '#1B4D3E',
    background_color: '#F4F2EC',
    categories: ['navigation', 'travel'],
    icons: ICONS,
  };
}

/**
 * `manifest.webmanifest` stays the English default; the client points the manifest link at the
 * copy for the selected language. Copying at build time keeps the icons and scopes in one place.
 */
function localizedManifests(): Plugin {
  return {
    name: 'pekwaab-localized-manifests',
    apply: 'build',
    generateBundle() {
      for (const language of LANGUAGES) {
        this.emitFile({
          type: 'asset',
          fileName: `manifest.${language}.webmanifest`,
          source: JSON.stringify(buildManifest(language), null, 2),
        });
      }
    },
  };
}

export default defineConfig({
  plugins: [
    react(),
    tailwindcss(),
    VitePWA({
      registerType: 'autoUpdate',
      manifest: buildManifest('en'),
      workbox: {
        globPatterns: ['**/*.{js,css,html,svg,png,ico,wasm,webmanifest}'],
        navigateFallback: 'index.html',
        cleanupOutdatedCaches: true,
        runtimeCaching: [
          {
            urlPattern: ({ request, url }) =>
              request.destination === 'image' && /\/\d+\/\d+\/\d+\.png$/.test(url.pathname),
            handler: 'CacheFirst',
            options: {
              cacheName: 'pekwaab-map-tiles',
              expiration: {
                maxEntries: 3_000,
                maxAgeSeconds: 60 * 60 * 24 * 30,
              },
              cacheableResponse: { statuses: [0, 200] },
            },
          },
          {
            urlPattern: ({ url }) => url.pathname.startsWith('/v1/'),
            handler: 'NetworkFirst',
            method: 'GET',
            options: {
              cacheName: 'pekwaab-api',
              networkTimeoutSeconds: 3,
              expiration: {
                maxEntries: 100,
                maxAgeSeconds: 60 * 60 * 24,
              },
              cacheableResponse: { statuses: [0, 200] },
            },
          },
        ],
      },
    }),
    localizedManifests(),
  ],
});
