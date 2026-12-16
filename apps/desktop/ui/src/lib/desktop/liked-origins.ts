/**
 * Where a like was made (stash-player `docs/sync-v1.md` §7.1): in Stash itself (the heart), or on a service whose Liked
 * Songs list holds the song. The Liked page sifts likes by it, as the phone's Liked page does.
 */

/** The places a like is made, in the order they are written and shown. */
export const ORIGINS = ['stash', 'spotify', 'youtube', 'soundcloud'] as const;
export type Origin = (typeof ORIGINS)[number];
/** A chip of the Liked page: every like, or those made in one place. */
export type LikedFilter = 'all' | Origin;

export const FILTER_LABELS: Record<LikedFilter, string> = { all: 'All', stash: 'Stash', spotify: 'Spotify', youtube: 'YouTube', soundcloud: 'SoundCloud' };

/** A like as these rules read it: `likedOn` absent is unknown (a like from before origins were kept), `[]` liked in no place this app knows. */
type Liked = { likedOn?: readonly string[] };

/** Where a like counts as made: an unknown one as made in Stash. */
export const originsOf = (like: Liked): readonly string[] => like.likedOn ?? ['stash'];

/** The heart: the Stash like alone (an unknown one counts as made in Stash). A like made only on a service is not hearted. */
export const hearted = (like: Liked): boolean => originsOf(like).includes('stash');

/** The chips, as the phone shows them: All, then one for each place that has likes; none when fewer than two places have. */
export function likedChips(likes: readonly Liked[]): LikedFilter[] {
	const has = ORIGINS.filter((o) => likes.some((l) => originsOf(l).includes(o)));
	return has.length >= 2 ? ['all', ...has] : [];
}

/** The chip in effect: the one chosen while it is shown, else All. */
export const shownFilter = (chosen: LikedFilter, chips: readonly LikedFilter[]): LikedFilter => (chips.includes(chosen) ? chosen : 'all');

/** The likes a chip shows: every one for All (those made in no place this app knows too), else those made there. */
export function byOrigin<T extends Liked>(likes: readonly T[], filter: LikedFilter): T[] {
	return filter === 'all' ? [...likes] : likes.filter((l) => originsOf(l).includes(filter));
}

/** A remembered chip read back: one of the chips, else All. */
export const filterOf = (v: string | null): LikedFilter => (v === 'all' || (ORIGINS as readonly string[]).includes(v ?? '') ? (v as LikedFilter) : 'all');
