// Hold to compare (spec §3): while the button is held the song is heard without the equalizer, at the same loudness.

/** One "held" when the button goes down (a pointer, Space or Enter; not again on a key's repeat or a second way in), one
 * "let go" when it comes up, however that happens (pointer up or cancelled, its capture lost, a key up, the focus gone). */
export function holdToCompare(send: (held: boolean) => void) {
	let held = false;
	return {
		get held() {
			return held;
		},
		down() {
			if (held) return;
			held = true;
			send(true);
		},
		up() {
			if (!held) return;
			held = false;
			send(false);
		}
	};
}
