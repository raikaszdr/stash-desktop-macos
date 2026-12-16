/** Library › Artists' orders (Artists.svelte), apart from the screen so they are tested. The core puts the artists in order. */
import type { ArtistSort } from '../core';

export const ARTIST_SORTS: { id: ArtistSort; label: string }[] = [
	{ id: 'name', label: 'A–Z' },
	{ id: 'songs', label: 'Most songs' },
	{ id: 'plays', label: 'Most played' },
	{ id: 'played', label: 'Recently played' },
	{ id: 'added', label: 'Recently added' }
];

/** Where the choice is kept on this computer. */
export const ARTIST_SORT_KEPT = 'stash.artists.sort';

export const isArtistSort = (v: unknown): v is ArtistSort => ARTIST_SORTS.some((s) => s.id === v);

/** The kept choice; A to Z when there is none or it is not one of the orders (an older build's, or nonsense). */
export const readArtistSort = (kept: string | null): ArtistSort => (isArtistSort(kept) ? kept : 'name');
