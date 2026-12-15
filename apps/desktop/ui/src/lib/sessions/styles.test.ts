import { describe, expect, it } from 'vitest';

/**
 * sessions.css is a plain stylesheet: it is on the page only once a module that imports it has loaded. Sessions show up away
 * from the Community page (Go live and the name question on Home, the room and the booth in the side panel), so each component
 * that wears one of its classes imports it itself, and its look comes wherever it is drawn. (12-13: Go live from Home came up
 * unstyled, "all cramped at the header", because only the Community page and the full-screen room imported it.)
 */
const sheet = Object.values(import.meta.glob('./sessions.css', { query: '?raw', import: 'default', eager: true }))[0] as string;
/** Every component, by its path from the project ("/src/…"). */
const sources = import.meta.glob('/src/**/*.svelte', { query: '?raw', import: 'default', eager: true }) as Record<string, string>;

/** The classes the stylesheet styles. */
const classes = new Set([...sheet.matchAll(/\.(ss-[\w-]+)/g)].map((m) => m[1]));
/** A component's markup and script: its own scoped <style> and its comments wear nothing. */
const worn = (src: string) => src.replace(/<style[\s\S]*?<\/style>/g, '').replace(/<!--[\s\S]*?-->/g, '');
const usesSheet = (src: string) => [...worn(src).matchAll(/(?<![\w-])(ss-[\w-]+)/g)].some((m) => classes.has(m[1]));
const importsSheet = (src: string) => /^\s*import\s+['"][^'"]*\/sessions\.css['"]/m.test(src);
/** Every page is drawn inside the root layout: a stylesheet it imports is there for everything. */
const layout = sources['/src/routes/+layout.svelte'];
const name = (path: string) => path.slice(1);

describe('the Sessions stylesheet', () => {
	it('is read, and the components are found', () => {
		expect(layout).toBeTruthy();
		expect(classes.size).toBeGreaterThan(50);
		const users = Object.keys(sources).filter((p) => usesSheet(sources[p])).map(name);
		expect(users).toEqual(
			expect.arrayContaining(['GoLive', 'NamePrompt', 'RoomPanel', 'BoothPanel', 'FaceTray', 'Floats', 'RoomFull', 'SessionsPage'].map((c) => `src/lib/sessions/${c}.svelte`))
		);
		// A class of another sheet that happens to start the same way (the bar's .ss-bar-live, shell.css) is not one of these.
		expect(classes.has('ss-bar-live')).toBe(false);
	});

	it('is loaded for every component that wears one of its classes', () => {
		const everywhere = importsSheet(layout);
		const unstyled = Object.keys(sources)
			.filter((p) => usesSheet(sources[p]) && !everywhere && !importsSheet(sources[p]))
			.map(name);
		expect(unstyled).toEqual([]);
	});
});
