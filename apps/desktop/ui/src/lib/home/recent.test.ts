import { describe, expect, it } from 'vitest';
import type { HistoryEntry, LibraryItem } from '../api';
import { descriptorKey } from '../identity';
import { jumpBackIn } from './jump';
import { historyShelves, LOCAL_RECENT_MAX, RECENT_MAX, recentlyPlayed } from './recent';

const NOW = Date.UTC(2026, 11, 15, 12);
const MIN = 60_000;
const DAY = 24 * 3600_000;

/** A song of the library (its row `id`), as app.ts `itemOfRow` makes it; a mirrored play the library has is this row too. */
const row = (id: number, title: string, artist: string, extra: Partial<LibraryItem> = {}): LibraryItem => {
	const item = { title, artist, refs: { lib: String(id) }, addedAt: 0, ...extra } as LibraryItem;
	return { ...item, key: descriptorKey(item) };
};
/** An add-on's track (a play of a song the library lacks, or another device's play that named its source). */
const found = (source: string, id: string, title: string, artist: string): LibraryItem => ({ title, artist, key: descriptorKey({ title, artist }), refs: { [source]: id }, addedAt: 0, here: false });
/** Another device's play kept only by its description: neither a row nor an add-on's track. */
const described = (title: string, artist: string): LibraryItem => ({ title, artist, key: descriptorKey({ title, artist }), refs: {}, addedAt: 0, here: false });

const here = (item: LibraryItem, minsAgo: number): HistoryEntry => ({ item, playedAt: NOW - minsAgo * MIN });
const on = (device: string) => (item: LibraryItem, minsAgo: number): HistoryEntry => ({ item, playedAt: NOW - minsAgo * MIN, origin: device });
const phone = on('Pixel 6');
const web = on('Chrome on Windows');

/** app.ts `playable`, the rule History's tap follows (`entryOf`): a row of the library, or an add-on's track. */
const playable = (i: LibraryItem) => /^\d+$/.test(i.refs.lib ?? '') || Object.keys(i.refs).some((k) => k !== 'lib');
/** Home for local files only: a file on this computer. */
const saved = (i: LibraryItem) => !!i.saved;

/** Home's "Recently played" before this change (routes/+page.svelte): this computer's plays only, each key once, 8 at most. */
function before(history: readonly HistoryEntry[]): LibraryItem[] {
	const seen = new Set<string>();
	const out: LibraryItem[] = [];
	for (const h of history) {
		if (h.origin || seen.has(h.item.key)) continue;
		seen.add(h.item.key);
		out.push(h.item);
		if (out.length === 8) break;
	}
	return out;
}

const ivy = row(1, 'Ivy', 'Frank Ocean', { isrc: 'USUM71607001' });
const ivyFromPhone = row(1, 'Ivy', 'Frank Ocean', { isrc: 'USUM71607001' }); // the mirror linked it to the same row
const ivyOtherIsrc = row(3, 'Ivy', 'Frank Ocean', { isrc: 'GBAAA0000001' }); // another recording with the same words
const ivyYoutube = found('youtube', 'AE005nZeF-A', 'Ivy', 'Frank Ocean'); // kept by its words and its YouTube id
const ivyHeard = found('tidal-addon', '7001', 'Ivy', 'Frank Ocean'); // played here from an add-on
const ivyDescribed = described('Ivy', 'Frank Ocean');
const nights = row(2, 'Nights', 'Frank Ocean');
const pink = found('youtube', 'uxpDa-c-4Mc', 'Pink + White', 'Frank Ocean');
const solo = found('youtube', 'solo-1', 'Solo', 'Frank Ocean');
const memo = described('Voice memo 3', 'Me');

const titles = (items: LibraryItem[]) => items.map((i) => i.title);

describe('recentlyPlayed (Home "Recently played")', () => {
	const cases: { name: string; history: HistoryEntry[]; want: LibraryItem[] }[] = [
		{ name: "this computer's plays only: newest first, each once, as before", history: [here(ivy, 1), here(nights, 2), here(ivy, 3), here(pink, 4)], want: [ivy, nights, pink] },
		{ name: "another device's plays only", history: [phone(solo, 1), phone(ivyFromPhone, 2)], want: [solo, ivyFromPhone] },
		{ name: 'the same song here and on the phone (the same row): once, at its newest play', history: [phone(ivyFromPhone, 1), here(nights, 2), here(ivy, 3)], want: [ivyFromPhone, nights] },
		{ name: 'the same song, here newest: once, this computer’s', history: [here(ivy, 1), phone(ivyFromPhone, 2), here(nights, 3)], want: [ivy, nights] },
		{ name: "the same song kept by the phone's words (no ISRC) and here by its ISRC: once (sameSong)", history: [phone(ivyYoutube, 1), here(ivy, 2)], want: [ivyYoutube] },
		{ name: 'the same song played on two other devices: once', history: [web(ivyYoutube, 1), phone(ivyFromPhone, 2)], want: [ivyYoutube] },
		{ name: 'two different ISRCs are two recordings: two cards', history: [here(ivy, 1), phone(ivyOtherIsrc, 2)], want: [ivy, ivyOtherIsrc] },
		{ name: "this computer's own plays under two keys stay two cards, as before", history: [here(ivy, 1), here(ivyHeard, 2)], want: [ivy, ivyHeard] },
		{ name: 'a song this computer cannot play (no row, no source) is left out', history: [phone(memo, 1), here(nights, 2), phone(solo, 3)], want: [nights, solo] },
		{ name: 'its newest play cannot be played here, an older one can: the older one, at its own play', history: [phone(ivyDescribed, 1), here(nights, 2), here(ivyHeard, 3)], want: [nights, ivyHeard] },
		{ name: 'nothing playable: no cards', history: [phone(memo, 1), phone(ivyDescribed, 2)], want: [] },
		{ name: "plays that started at the same moment stay in History's order (here first)", history: [here(nights, 1), phone(solo, 1)], want: [nights, solo] },
		{ name: "plays that started at the same moment stay in History's order (phone first)", history: [phone(solo, 1), here(nights, 1)], want: [solo, nights] },
		{ name: 'the same song at the same moment on both: once, the first History lists', history: [here(ivy, 1), phone(ivyFromPhone, 1)], want: [ivy] },
		{ name: 'no plays: no cards', history: [], want: [] }
	];
	it.each(cases)('$name', ({ history, want }) => {
		const got = recentlyPlayed(history, playable);
		expect(titles(got)).toEqual(titles(want));
		got.forEach((g, i) => expect(g).toBe(want[i]));
	});

	it('shows at most 8 cards on Home, 12 on Home for local files only', () => {
		const many = Array.from({ length: 15 }, (_, n) => (n % 2 ? phone : here)(row(100 + n, `Song ${n}`, 'Band', { saved: true }), n + 1));
		expect(RECENT_MAX).toBe(8);
		expect(LOCAL_RECENT_MAX).toBe(12);
		expect(titles(recentlyPlayed(many, playable))).toEqual(Array.from({ length: 8 }, (_, n) => `Song ${n}`));
		expect(titles(recentlyPlayed(many, saved, LOCAL_RECENT_MAX))).toEqual(Array.from({ length: 12 }, (_, n) => `Song ${n}`));
	});

	it('the cap counts cards, not plays: repeats and songs left out do not use it up', () => {
		const history = [here(ivy, 1), phone(ivyFromPhone, 2), phone(memo, 3), ...Array.from({ length: 9 }, (_, n) => here(row(200 + n, `Song ${n}`, 'Band'), n + 4))];
		expect(titles(recentlyPlayed(history, playable))).toEqual(['Ivy', ...Array.from({ length: 7 }, (_, n) => `Song ${n}`)]);
	});

	it("with no other device's plays it is exactly Home's row as before", () => {
		const own = [here(ivy, 1), here(nights, 2), here(ivyHeard, 3), here(ivy, 4), here(pink, 5), ...Array.from({ length: 10 }, (_, n) => here(row(300 + n, `Song ${n}`, 'Band'), n + 6))];
		const got = recentlyPlayed(own, playable);
		expect(got).toEqual(before(own));
		got.forEach((g, i) => expect(g).toBe(before(own)[i]));
	});

	it('Home for local files only: files here, from any device; what is not a file here is left out', () => {
		const file = row(10, 'Track 1', 'Local Band', { saved: true });
		const fileFromPhone = row(10, 'Track 1', 'Local Band', { saved: true });
		const other = row(11, 'Track 2', 'Local Band', { saved: true });
		const history = [phone(fileFromPhone, 1), here(nights, 2), phone(solo, 3), here(other, 4), here(file, 5)];
		expect(recentlyPlayed(history, saved, LOCAL_RECENT_MAX)).toEqual([fileFromPhone, other]);
		// No other device's plays: as before (`h.origin || !h.item.saved` passed over, each key once).
		expect(recentlyPlayed([here(nights, 1), here(other, 2), here(file, 3), here(other, 4)], saved, LOCAL_RECENT_MAX)).toEqual([other, file]);
	});
});

describe('historyShelves (Home: "Recently played" from every device, "Jump back in" this computer’s)', () => {
	const song = (id: number, album: string): LibraryItem => row(id, `s${id}`, 'A', { album });
	const a1 = song(1, 'Alpha'), a2 = song(2, 'Alpha'), b1 = song(3, 'Beta'), c1 = song(4, 'Gamma'), d1 = song(5, 'Delta'), z1 = song(6, 'Zeta');
	const days = (item: LibraryItem, ...ago: number[]): HistoryEntry[] => ago.map((d) => ({ item, playedAt: NOW - d * DAY }));
	const onPhone = (item: LibraryItem, ...ago: number[]): HistoryEntry[] => ago.map((d) => ({ item, playedAt: NOW - d * DAY, origin: 'Pixel 6' }));
	// Eight singles (no album) played here in the last hours fill this computer's own "Recently played", so the albums can be jumped back into.
	const singles = Array.from({ length: 8 }, (_, n) => days(row(50 + n, `single ${n}`, 'B'), (n + 1) / 24)).flat();
	const own = [...singles, ...days(a1, 3, 5), ...days(a2, 6), ...days(b1, 4, 9, 10), ...days(c1, 2, 8), ...days(d1, 7, 12)].sort((x, y) => y.playedAt - x.playedAt);
	const merged = (extra: HistoryEntry[]) => [...own, ...extra].sort((x, y) => y.playedAt - x.playedAt);
	const albums = (gs: LibraryItem[][]) => gs.map((g) => g[0].album);

	it("Jump back in does not change when another device's plays come in", () => {
		const alone = historyShelves(own, playable, NOW);
		// Before this change: own plays, leaving out what the own-only "Recently played" showed.
		const was = jumpBackIn(own, new Set(before(own).map((i) => i.key)), NOW);
		expect(alone.albums).toEqual(was);
		// The phone played a Beta song an hour ago (it now leads "Recently played") and a whole album of its own three times.
		const withPhone = historyShelves(merged([...onPhone(b1, 0.04), ...onPhone(z1, 3, 4, 5)]), playable, NOW);
		expect(withPhone.recent[0]).toBe(b1);
		expect(withPhone.albums).toEqual(was);
		expect(albums(withPhone.albums)).toContain('Beta');
		expect(albums(withPhone.albums)).not.toContain('Zeta');
	});

	it("with no other device's plays both shelves are as before", () => {
		const s = historyShelves(own, playable, NOW);
		expect(s.recent).toEqual(before(own));
		expect(s.albums).toEqual(jumpBackIn(own, new Set(before(own).map((i) => i.key)), NOW));
	});
});
