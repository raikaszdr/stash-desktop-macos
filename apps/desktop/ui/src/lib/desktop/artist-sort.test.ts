import { describe, expect, it } from 'vitest';
import { artistsPath } from '../core';
import { ARTIST_SORTS, isArtistSort, readArtistSort } from './artist-sort';

describe('the artists’ order', () => {
	it('is the kept choice, else A to Z', () => {
		for (const s of ARTIST_SORTS) expect(readArtistSort(s.id)).toBe(s.id);
		expect(readArtistSort(null)).toBe('name');
		expect(readArtistSort('')).toBe('name');
		expect(readArtistSort('Most played')).toBe('name');
		expect(readArtistSort('PLAYS')).toBe('name');
		expect(isArtistSort('recent')).toBe(false);
	});

	it('offers the five orders, A to Z first', () => {
		expect(ARTIST_SORTS.map((s) => [s.id, s.label])).toEqual([
			['name', 'A–Z'],
			['songs', 'Most songs'],
			['plays', 'Most played'],
			['played', 'Recently played'],
			['added', 'Recently added']
		]);
	});

	it('is asked of the core by its name; A to Z asks for none, as before', () => {
		expect(artistsPath(0, 120, false, 'name')).toBe('/api/artists?offset=0&limit=120');
		expect(artistsPath(120, 120, true, 'name')).toBe('/api/artists?offset=120&limit=120&here=1');
		for (const s of ARTIST_SORTS.filter((s) => s.id !== 'name')) {
			expect(artistsPath(240, 120, false, s.id)).toBe(`/api/artists?offset=240&limit=120&sort=${s.id}`);
			expect(artistsPath(0, 120, true, s.id)).toBe(`/api/artists?offset=0&limit=120&here=1&sort=${s.id}`);
		}
	});
});
