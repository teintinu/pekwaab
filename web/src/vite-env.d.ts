/// <reference types="vite/client" />

interface ViteTypeOptions {
  strictImportMetaEnv: unknown;
}

interface ImportMetaEnv {
  readonly VITE_API_URL?: string;
  readonly VITE_TILE_URL?: string;
  readonly VITE_SWARM_URL?: string;
  readonly VITE_SWARM_TRANSPORT?: 'trystero' | 'signaling';
}
