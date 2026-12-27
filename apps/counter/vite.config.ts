import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

// The counter is a desktop app; it is also served as a plain page so the UI can be tested in
// a browser with the Tauri bridge mocked (TRD D-07).
export default defineConfig({
  plugins: [react()],
  server: { port: 5173, strictPort: true },
  build: { outDir: 'dist', target: 'es2022', sourcemap: true },
});
