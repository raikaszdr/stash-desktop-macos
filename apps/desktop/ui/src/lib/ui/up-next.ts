/**
 * Up next's Move up and Move down (the song menu, ContextMenu.svelte), by places in the whole queue. A song moves up only while it
 * stays after the one playing: the first song of Up next, moved up, would go before it, where it would not play.
 */

/** Move up: the song is more than one place after the one playing (`playing` is -1, or not given, when nothing plays). */
export function canMoveUp(at: number, playing = -1): boolean {
	return at > Math.max(playing, -1) + 1;
}

/** Move down: a song follows it in the queue. */
export function canMoveDown(at: number, length: number | undefined): boolean {
	return length !== undefined && at < length - 1;
}
