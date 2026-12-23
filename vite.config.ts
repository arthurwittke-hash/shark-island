import { defineConfig } from 'vite';

export default defineConfig({
  clearScreen: false,
  server: { port: 1420, strictPort: true, host: '127.0.0.1' },
  build: {
    target: 'safari17', chunkSizeWarningLimit: 1200,
    rolldownOptions: { input: ['index.html', 'cursor.html'] },
  },
});
