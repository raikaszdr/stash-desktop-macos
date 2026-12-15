import { describe, expect, it } from 'vitest';
import { tableQuery, type TableSort } from '../core';
import { CHOOSABLE, COLUMNS, DEFAULT_COLUMNS, columnsFor, firstDown, formatOf, gridOf, keptColumns, readColumns, readSort, sortKept } from './song-table';

describe('the table’s columns', () => {
	it('start as the default, with the title always there', () => {
		expect(readColumns(null)).toEqual(DEFAULT_COLUMNS);
		expect(readColumns('')).toEqual(DEFAULT_COLUMNS);
		expect(readColumns('nonsense')).toEqual(DEFAULT_COLUMNS);
		expect(readColumns('genre')).toEqual(['title', 'genre']);
	});

	it('keep the table’s own order, whatever order they were chosen in', () => {
		expect(readColumns('plays,year,title,track,cover')).toEqual(['cover', 'track', 'title', 'year', 'plays']);
		expect(readColumns('played,title,added')).toEqual(['title', 'added', 'played']);
	});

	it('make one grid track a column', () => {
		const cols = COLUMNS.filter((c) => ['title', 'year'].includes(c.id));
		expect(gridOf(cols)).toBe('minmax(140px, 3fr) 60px');
	});

	it('show when a song was added by default, and once in a table kept before that', () => {
		expect(DEFAULT_COLUMNS).toContain('added');
		expect(keptColumns(null, null)).toEqual(DEFAULT_COLUMNS);
		// The default before: Added joins it, in its place.
		expect(keptColumns(null, 'cover,title,artist,album,genre,year,length,format')).toEqual(DEFAULT_COLUMNS);
		// A choice of the listener's: kept, with Added.
		expect(keptColumns(null, 'title,plays')).toEqual(['title', 'added', 'plays']);
		expect(keptColumns(null, 'nonsense')).toEqual(DEFAULT_COLUMNS);
		// Kept since: as it is, Added hidden again included.
		expect(keptColumns('title,artist', 'cover,title,artist,album')).toEqual(['title', 'artist']);
	});

	it('have when a song was liked on the liked songs’ table only, always there', () => {
		const ids = (liked: boolean) => columnsFor(['title', 'artist', 'played'], liked).map((c) => c.id);
		expect(ids(false)).toEqual(['title', 'artist', 'played']);
		expect(ids(true)).toEqual(['title', 'artist', 'liked', 'played']);
		expect(CHOOSABLE.map((c) => c.id)).not.toContain('liked');
		expect(CHOOSABLE.map((c) => c.id)).toContain('played');
		// Never kept as a choice: the liked songs' table shows it of itself.
		expect(readColumns('title,liked')).toEqual(['title']);
	});
});

describe('the table’s order', () => {
	it('is the kept one, else the table’s own', () => {
		expect(readSort('year', '1', false)).toEqual({ sort: 'year', down: true });
		expect(readSort('played', null, false)).toEqual({ sort: 'played', down: false });
		expect(readSort(null, null, false)).toEqual({ sort: 'artist', down: false });
		expect(readSort('bogus', '1', false)).toEqual({ sort: 'artist', down: false });
		// The liked songs: newest like first.
		expect(readSort(null, null, true)).toEqual({ sort: 'liked', down: true });
		expect(readSort('bogus', '0', true)).toEqual({ sort: 'liked', down: true });
		expect(readSort('plays', '1', true)).toEqual({ sort: 'plays', down: true });
		// When a song was liked orders the liked songs only.
		expect(readSort('liked', '1', false)).toEqual({ sort: 'artist', down: false });
	});

	it('is kept apart for the library and the liked songs', () => {
		expect(sortKept(false)).toEqual({ sort: 'stash.table.sort', down: 'stash.table.down' });
		expect(sortKept(true).sort).not.toBe(sortKept(false).sort);
		expect(sortKept(true).down).not.toBe(sortKept(false).down);
	});

	it('starts newest or most first for the times and the plays', () => {
		const first = (['title', 'artist', 'added', 'plays', 'played', 'liked', 'year'] as TableSort[]).map((s) => [s, firstDown(s)]);
		expect(first).toEqual([
			['title', false],
			['artist', false],
			['added', true],
			['plays', true],
			['played', true],
			['liked', true],
			['year', false]
		]);
	});

	it('is asked of the core with the liked songs only when it is their table', () => {
		expect(tableQuery({ sort: 'played', down: true })).toBe('sort=played&down=1');
		expect(tableQuery({ sort: 'liked', down: true, liked: true })).toBe('sort=liked&down=1&liked=1');
		expect(tableQuery({ sort: 'plays', down: false, liked: false, here: true })).toBe('sort=plays&down=0&here=1');
		// Every column's order is one the core knows by that name.
		for (const c of COLUMNS) if (c.sort) expect(tableQuery({ sort: c.sort, down: false })).toBe(`sort=${c.sort}&down=0`);
	});
});

describe('a song’s format', () => {
	it('reads as a listener writes it', () => {
		expect(formatOf({ codec: 'flac', bit_depth: 24, sample_rate: 96000, bitrate: 2800 })).toBe('FLAC 24/96');
		expect(formatOf({ codec: 'flac', bit_depth: 16, sample_rate: 44100, bitrate: 900 })).toBe('FLAC 16/44.1');
		expect(formatOf({ codec: 'mp3', bit_depth: null, sample_rate: 44100, bitrate: 320 })).toBe('MP3 320');
		expect(formatOf({ codec: 'aac', bit_depth: null, sample_rate: null, bitrate: null })).toBe('AAC');
		expect(formatOf({ codec: 'pcm', bit_depth: 16, sample_rate: 48000, bitrate: null })).toBe('WAV 16/48');
		expect(formatOf({ codec: null, bit_depth: null, sample_rate: null, bitrate: null })).toBe('');
	});
});
