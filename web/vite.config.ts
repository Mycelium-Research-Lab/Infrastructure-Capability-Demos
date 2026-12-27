import { defineConfig } from 'vite';

const base = process.env.PAGES_BASE ?? '/Infrastructure-Capability-Demos/';

export default defineConfig({
  base,
  publicDir: 'public',
  build: {
    outDir: '../site',
    emptyOutDir: true,
    assetsDir: 'assets',
    sourcemap: false,
  },
  server: {
    port: 5173,
    strictPort: true,
  },
  preview: {
    port: 4173,
    strictPort: true,
  },
});
