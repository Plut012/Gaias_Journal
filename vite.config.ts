import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

// https://tauri.app/v2/guides/getting-started/setup/vite/
const host = process.env.TAURI_DEV_HOST;

export default defineConfig({
	plugins: [sveltekit()],
	// Tauri uses Vite's dev server. Prevent Vite from obscuring Rust errors.
	clearScreen: false,
	server: {
		port: 5173,
		strictPort: true,
		host: host || false,
		hmr: host
			? {
					protocol: 'ws',
					host,
					port: 5183
				}
			: undefined,
		watch: {
			// Tell Vite to ignore watching `src-tauri`
			ignored: ['**/src-tauri/**']
		}
	},
	// ENV variables starting with TAURI_ are exposed to the frontend.
	envPrefix: ['VITE_', 'TAURI_ENV_*'],
	build: {
		// Tauri supports es2021
		target:
			process.env.TAURI_ENV_PLATFORM === 'windows'
				? 'chrome105'
				: 'safari13',
		// Don't minify for debug builds
		minify: !process.env.TAURI_ENV_DEBUG ? 'esbuild' : false,
		// Produce sourcemaps for debug builds
		sourcemap: !!process.env.TAURI_ENV_DEBUG
	}
});
