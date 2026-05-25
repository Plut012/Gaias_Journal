import adapter from '@sveltejs/adapter-static';

/** @type {import('@sveltejs/kit').Config} */
const config = {
	kit: {
		adapter: adapter({
			// Tauri serves the built output as static files.
			fallback: 'index.html'
		})
	}
};

export default config;
