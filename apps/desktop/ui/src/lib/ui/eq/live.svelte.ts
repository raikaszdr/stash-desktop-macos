// The equalizer as a view shows it while it is changed: a band dragged, a box typed in, a look picked is shown at once, and
// held until the core says the same (or a while after the last change, when it says otherwise). Hold to compare and the looks'
// menu live here too, for the popover and Settings › Sound alike.
import { player } from '../../app';
import type { CoreEq } from '../../core';
import { trouble } from '../../desktop/folders.svelte';
import { S, ui } from '../state.svelte';
import { holdToCompare } from './compare';
import { sameBands } from './curve';

const ZERO = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
/** How long what was just set is shown when the core says something else (it refused, or put it on its steps). */
const HOLD_MS = 4000;

export class EqLive {
	#bands = $state<number[] | null>(null);
	#bass = $state<number | null>(null);
	#treble = $state<number | null>(null);
	#dragging = false;
	#timer: ReturnType<typeof setTimeout> | undefined;
	/** Held to compare, as the button is (the core's `comparing` follows). */
	holding = $state(false);
	#hold = holdToCompare((held) => {
		this.holding = held;
		player.compareEq(held);
	});

	get eq(): CoreEq {
		return S.v.eq;
	}
	get bands(): number[] {
		return this.#bands ?? S.v.eq.bands;
	}
	get bass(): number {
		return this.#bass ?? S.v.eq.bass;
	}
	get treble(): number {
		return this.#treble ?? S.v.eq.treble;
	}
	/** Something set away from flat turns it on (the core does the same). */
	get on(): boolean {
		return S.v.eq.on || (this.#bands !== null && this.#bands.some((b) => b !== 0)) || !!this.#bass || !!this.#treble;
	}
	get comparing(): boolean {
		return this.holding || S.v.eq.comparing;
	}

	setBand(band: number, db: number) {
		const bands = this.bands.slice();
		bands[band] = db;
		this.#bands = bands;
		player.setEq({ bands });
		this.#later();
	}
	setTone(which: 'bass' | 'treble', db: number) {
		if (which === 'bass') this.#bass = db;
		else this.#treble = db;
		player.setEq(which === 'bass' ? { bass: db } : { treble: db });
		this.#later();
	}
	pick(id: string) {
		const look = S.v.eq.looks.find((l) => l.id === id);
		if (look) this.#bands = look.bands.slice();
		player.setEq({ look: id });
		this.#later();
	}
	/** Bands, Bass and Treble to 0: the look Flat. */
	reset() {
		this.#bands = ZERO;
		this.#bass = 0;
		this.#treble = 0;
		player.setEq({ reset: true });
		this.#later();
	}
	setOn(on: boolean) {
		player.setEq({ on });
	}
	dragging(now: boolean) {
		this.#dragging = now;
		if (!now) this.settle(S.v.eq);
	}
	/** What was just set is let go once the core says the same. Called with every state the core sends. */
	settle(eq: CoreEq) {
		if (this.#dragging) return;
		if (this.#bands && sameBands(this.#bands, eq.bands)) this.#bands = null;
		if (this.#bass !== null && this.#bass === eq.bass) this.#bass = null;
		if (this.#treble !== null && this.#treble === eq.treble) this.#treble = null;
	}
	#later() {
		clearTimeout(this.#timer);
		this.#timer = setTimeout(() => {
			if (this.#dragging) return this.#later();
			this.#bands = null;
			this.#bass = null;
			this.#treble = null;
		}, HOLD_MS);
	}

	compareDown() {
		this.#hold.down();
	}
	compareUp() {
		this.#hold.up();
	}
	/** The view goes: a compare still held is let go, and nothing waits. */
	destroy() {
		this.#hold.up();
		clearTimeout(this.#timer);
	}

	/** A saved look's menu (right-click, or the keyboard's menu key): rename in place, or delete. */
	lookMenu(e: MouseEvent, id: string) {
		const look = S.v.eq.looks.find((l) => l.id === id);
		if (!look?.own) return;
		e.preventDefault();
		const el = e.currentTarget as HTMLElement;
		const r = el.getBoundingClientRect();
		const keyboard = e.clientX === 0 && e.clientY === 0;
		ui.openChoices({
			x: keyboard ? r.left : e.clientX,
			y: keyboard ? r.bottom + 4 : e.clientY,
			label: `Look ${look.name}`,
			title: look.name,
			anchor: el,
			choices: [
				{
					icon: 'edit',
					label: 'Rename',
					ask: { value: look.name, placeholder: 'A name for this look', submit: 'Rename', make: (name) => void player.renameEqLook(id, name).catch((x) => ui.toast(trouble(x))) }
				},
				{ icon: 'delete', label: 'Delete', danger: true, run: () => player.deleteEqLook(id) }
			]
		});
	}
}
