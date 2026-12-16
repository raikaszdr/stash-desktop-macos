import type { HistoryEntry, LibraryItem } from '../api';
import { sameSong } from '../identity';
import { jumpBackIn } from './jump';

/** How many songs Home's "Recently played" shows. */
export const RECENT_MAX = 8;
/** How many it shows on Home for local files only (LocalHome), which has fewer shelves. */
export const LOCAL_RECENT_MAX = 12;

/**
 * Home's "Recently played": the songs played lately on any of the listener's devices, newest first, each once (as the phone's
 * Home). `history` is History's own list (app.ts `loadHistory`: this computer's plays, its plays of songs the library lacks, and
 * the plays of the listener's other devices, `origin` set, merged newest first); its order is kept, so plays that started at
 * the same moment stay in History's order.
 *
 * - A play of a song this computer cannot play (`plays` false) is passed over, as History's tap passes over it.
 * - One song, one card, at its newest play. Two plays are one song when they have the same key (this computer's own plays, as
 *   before), or when one of them is another device's and they are `sameSong` (the mirror's rule: the same ISRC, else the same
 *   words with no ISRC that disagrees). The mirror gives another device's play of a song the library has that row, so it has
 *   the row's key already; `sameSong` catches a play kept by its description (the library had no such song when it came).
 * - At most `max` cards.
 */
export function recentlyPlayed(history: readonly HistoryEntry[], plays: (item: LibraryItem) => boolean, max = RECENT_MAX): LibraryItem[] {
	const taken: HistoryEntry[] = [];
	for (const h of history) {
		if (taken.length >= max) break;
		if (!plays(h.item)) continue;
		if (taken.some((t) => t.item.key === h.item.key || (!!(t.origin || h.origin) && sameSong(t.item, h.item)))) continue;
		taken.push(h);
	}
	return taken.map((t) => t.item);
}

/**
 * Home's two shelves read from the listening history. "Recently played" is every device's (`recentlyPlayed`). "Jump back in"
 * stays this computer's: its own plays only, leaving out the albums of what this computer's own plays alone would put in
 * "Recently played", exactly as before other devices' plays came to Home.
 */
export function historyShelves(
	history: readonly HistoryEntry[],
	plays: (item: LibraryItem) => boolean,
	now = Date.now()
): { recent: LibraryItem[]; albums: LibraryItem[][] } {
	const mine = history.filter((h) => !h.origin);
	const ownRecent = new Set(recentlyPlayed(mine, plays).map((i) => i.key));
	return { recent: recentlyPlayed(history, plays), albums: jumpBackIn(mine, ownRecent, now) };
}
