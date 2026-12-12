import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';

// The server embeds `dist/` into the binary and serves it from `/`. `assetsDir` is "static" so
// that `/assets/` stays free for user images later on.
export default defineConfig({
  plugins: [react()],
  build: {
    outDir: 'dist',
    assetsDir: 'static',
    target: 'es2020',
    sourcemap: false,
  },
});
