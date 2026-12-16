/** The song table's columns and what they show (SongTable.svelte), apart from the screen so they are tested. */
import type { TableRow, TableSort } from '../core';

export type ColumnId = 'cover' | 'track' | 'title' | 'artist' | 'album' | 'genre' | 'year' | 'length' | 'format' | 'added' | 'liked' | 'played' | 'plays';

export type Column = {
	id: ColumnId;
	name: string;
	/** A share of the width left after the fixed columns, or a fixed width in px. */
	width: string;
	sort?: TableSort;
	/** Numbers, set to the right. */
	num?: boolean;
	/** Always shown. */
	fixed?: boolean;
};

export const COLUMNS: Column[] = [
	{ id: 'cover', name: '', width: '30px' },
	{ id: 'track', name: '#', width: '36px', num: true },
	{ id: 'title', name: 'Title', width: 'minmax(140px, 3fr)', sort: 'title', fixed: true },
	{ id: 'artist', name: 'Artist', width: 'minmax(100px, 2fr)', sort: 'artist' },
	{ id: 'album', name: 'Album', width: 'minmax(100px, 2fr)', sort: 'album' },
	{ id: 'genre', name: 'Genre', width: 'minmax(80px, 1.2fr)', sort: 'genre' },
	{ id: 'year', name: 'Year', width: '60px', sort: 'year', num: true },
	{ id: 'length', name: 'Length', width: '76px', sort: 'length', num: true },
	{ id: 'format', name: 'Format', width: '112px', sort: 'format' },
	{ id: 'added', name: 'Added', width: '104px', sort: 'added' },
	// When the song was liked: the liked songs' table only, where it is always shown (its order is theirs by default).
	{ id: 'liked', name: 'Liked', width: '104px', sort: 'liked' },
	{ id: 'played', name: 'Last played', width: '104px', sort: 'played' },
	{ id: 'plays', name: 'Plays', width: '64px', sort: 'plays', num: true }
];

/** The columns shown until the listener chooses: when a song was added is one, so that order is a click away. */
export const DEFAULT_COLUMNS: ColumnId[] = ['cover', 'title', 'artist', 'album', 'genre', 'year', 'length', 'format', 'added'];

/** The listener's kept choice of columns, in the table's own order; the default when there is none or it is nonsense. */
export function readColumns(kept: string | null): ColumnId[] {
	if (!kept) return DEFAULT_COLUMNS;
	const asked = new Set(kept.split(','));
	const known = COLUMNS.filter((c) => c.fixed || (c.id !== 'liked' && asked.has(c.id))).map((c) => c.id);
	return known.length > 1 || asked.has('title') ? known : DEFAULT_COLUMNS;
}

/** Where the choice of columns is kept. The one before Added was shown by default (`COLUMNS_KEPT_BEFORE`) is read once. */
export const COLUMNS_KEPT = 'stash.table.cols.3';
export const COLUMNS_KEPT_BEFORE = 'stash.table.cols.2';

/**
 * The columns shown: the kept choice; else the choice kept before Added was a default column, with Added now shown too (every
 * table kept that one, the default included, so the new default reaches every table once; hidden again, it stays hidden);
 * else the default.
 */
export function keptColumns(kept: string | null, before: string | null): ColumnId[] {
	if (kept) return readColumns(kept);
	if (!before) return DEFAULT_COLUMNS;
	const had = readColumns(before);
	return COLUMNS.filter((c) => c.id === 'added' || had.includes(c.id)).map((c) => c.id);
}

/** The columns the listener can show or hide (Columns): not the title, nor the liked table's own. */
export const CHOOSABLE: Column[] = COLUMNS.filter((c) => !c.fixed && c.id !== 'liked');

/** The columns drawn: the title, the ones chosen, and on the liked songs' table when each was liked. */
export const columnsFor = (shown: readonly ColumnId[], liked: boolean): Column[] =>
	COLUMNS.filter((c) => (c.id === 'liked' ? liked : c.fixed || shown.includes(c.id)));

/** The orders the table has: one a column. When each song was liked orders the liked songs' table only. */
const SORTS = new Set<TableSort>(COLUMNS.flatMap((c) => (c.sort ? [c.sort] : [])));

/** Where a table keeps its order: the library's (Songs), or the liked songs'. */
export const sortKept = (liked: boolean) => (liked ? { sort: 'stash.likes.table.sort', down: 'stash.likes.table.down' } : { sort: 'stash.table.sort', down: 'stash.table.down' });

/**
 * The kept order, or the table's own when there is none or it is not one this table has (an older build's, or nonsense): by
 * artist for the library, the newest like first for the liked songs.
 */
export function readSort(kept: string | null, keptDown: string | null, liked: boolean): { sort: TableSort; down: boolean } {
	const known = kept !== null && SORTS.has(kept as TableSort) && (liked || kept !== 'liked');
	if (!known) return liked ? { sort: 'liked', down: true } : { sort: 'artist', down: false };
	return { sort: kept as TableSort, down: keptDown === '1' };
}

/** Which way a column sorts when it is first chosen: newest and most played first is what those columns are for. */
export const firstDown = (id: TableSort): boolean => id === 'added' || id === 'plays' || id === 'played' || id === 'liked';

export const gridOf = (columns: Column[]): string => columns.map((c) => c.width).join(' ');

/** A song's format as a listener reads it: "FLAC 24/96", "FLAC 16/44.1", "MP3 320", "AAC". */
export function formatOf(r: Pick<TableRow, 'codec' | 'bit_depth' | 'sample_rate' | 'bitrate'>): string {
	if (!r.codec) return '';
	const name = r.codec === 'pcm' ? 'WAV' : r.codec.toUpperCase();
	if (r.bit_depth && r.sample_rate) {
		const khz = r.sample_rate / 1000;
		return `${name} ${r.bit_depth}/${Number.isInteger(khz) ? khz : khz.toFixed(1)}`;
	}
	return r.bitrate ? `${name} ${r.bitrate}` : name;
}
