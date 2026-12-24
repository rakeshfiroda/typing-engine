import { svelte } from '@sveltejs/vite-plugin-svelte';
import { viteSingleFile } from 'vite-plugin-singlefile';
import { defineConfig } from 'vitest/config';

export default defineConfig({
  // One HTML file with everything inside: opens offline, hosts anywhere.
  plugins: [svelte(), viteSingleFile()],
  build: { target: 'es2024' },
});
