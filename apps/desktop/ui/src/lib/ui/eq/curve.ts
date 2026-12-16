// The equalizer's curve as the window draws it, worked out as the core works it out (crates/stash-core/src/eq.rs, the
// reference of the shared spec 14-eq-b-spec.md): the ten bands' solve, the RBJ filters' response, the plot's mapping
// between dB and pixels, and the words of a value. The core says what plays; this draws it at once while a band is
// dragged, before the core has answered.
import type { CoreEq, EqFilter, EqPatch } from '../../core';

/** The ten bands' centres, in Hz. */
export const HZ = [31.25, 62.5, 125, 250, 500, 1000, 2000, 4000, 8000, 16000] as const;
/** Their labels under the plot. */
export const LABELS = ['31', '62', '125', '250', '500', '1k', '2k', '4k', '8k', '16k'] as const;
/** A band's name for a screen reader ("31 Hz", "1 kHz"). */
export const SPOKEN = HZ.map((hz) => (hz >= 1000 ? `${hz / 1000} kHz` : `${Math.round(hz)} Hz`));
/** The bands' Q: √2 (an octave apart, they meet at −3 dB of each other's gain). */
export const Q = Math.SQRT2;
export const BAND_MOST = 12;
export const TONE_MOST = 6;
export const STEP = 0.5;
const SOLVED_MOST = 18;
const ROUNDS = 8;
/** The rate the solve and the curve are worked out at. */
export const RATE = 48_000;
export const BASS = { hz: 105, q: 0.71 } as const;
export const TREBLE = { hz: 6000, q: 0.71 } as const;

type Coefs = { num: [number, number, number]; den: [number, number, number] };
type Shape = Pick<EqFilter, 'kind' | 'hz' | 'width_type' | 'width' | 'db'>;

/** A filter's coefficients at `rate`, as FFmpeg works them out (the RBJ cookbook's), not divided by a0. */
export function coefficients(f: Shape, rate = RATE): Coefs {
	const amp = Math.pow(10, f.db / 40);
	const w0 = (2 * Math.PI * f.hz) / rate;
	const sin = Math.sin(w0);
	const cos = Math.cos(w0);
	let alpha: number;
	if (f.width_type === 'q') alpha = sin / (2 * f.width);
	else if (f.width_type === 'octaves') alpha = sin * Math.sinh(((Math.LN2 / 2) * f.width * w0) / sin);
	else alpha = (sin / 2) * Math.sqrt((amp + 1 / amp) * (1 / f.width - 1) + 2);
	const root = 2 * Math.sqrt(amp) * alpha;
	const up = amp + 1;
	const down = amp - 1;
	if (f.kind === 'peak') return { num: [1 + alpha * amp, -2 * cos, 1 - alpha * amp], den: [1 + alpha / amp, -2 * cos, 1 - alpha / amp] };
	if (f.kind === 'low-shelf')
		return {
			num: [amp * (up - down * cos + root), 2 * amp * (down - up * cos), amp * (up - down * cos - root)],
			den: [up + down * cos + root, -2 * (down + up * cos), up + down * cos - root]
		};
	return {
		num: [amp * (up + down * cos + root), -2 * amp * (down + up * cos), amp * (up + down * cos - root)],
		den: [up - down * cos + root, 2 * (down - up * cos), up - down * cos - root]
	};
}

/** A filter's gain in dB at `hz` in a file of `rate` Hz. */
export function dbAt(c: Coefs, hz: number, rate = RATE): number {
	const w = (2 * Math.PI * hz) / rate;
	const sin = Math.sin(w);
	const cos = Math.cos(w);
	const power = (x: number[]) => ((x[0] + x[2]) * cos + x[1]) ** 2 + ((x[0] - x[2]) * sin) ** 2;
	return 10 * Math.log10(power(c.num) / power(c.den));
}

/** A filter plays in a file of `rate` Hz only below 0.49 of the rate. */
const holds = (hz: number, rate: number) => hz < 0.49 * rate;

/** Several filters' curve in dB at `hz` (those the rate holds). */
export function curveAt(filters: Shape[], hz: number, rate = RATE): number {
	let sum = 0;
	for (const f of filters) if (holds(f.hz, rate)) sum += dbAt(coefficients(f, rate), hz, rate);
	return sum;
}

const peak = (hz: number, db: number): Shape => ({ kind: 'peak', hz, width_type: 'q', width: Q, db });

/** The bands' filters' gains for the ten sliders, so what is heard at each band is its slider (the spec's solve): g = t,
 * then 8 rounds of g[j] = (g[j] + t[j]) − R[j], R the ten peaks' curve at the centres at 48 kHz; then each within ±18. */
export function solve(targets: readonly number[]): number[] {
	let gains = targets.slice(0, 10);
	for (let round = 0; round < ROUNDS; round++) {
		const filters = gains.map((g, j) => coefficients(peak(HZ[j], g)));
		const heard = HZ.map((hz) => filters.reduce((sum, f) => sum + dbAt(f, hz), 0));
		gains = gains.map((g, j) => g + targets[j] - heard[j]);
	}
	return gains.map((g) => Math.max(-SOLVED_MOST, Math.min(SOLVED_MOST, g)));
}

/** The filters of the ten bands (solved), Bass and Treble: what the sliders make, without a file's correction. */
export function ownFilters(bands: readonly number[], bass: number, treble: number): Shape[] {
	const gains = solve(bands);
	return [
		...gains.map((g, j) => peak(HZ[j], g)),
		{ kind: 'low-shelf', hz: BASS.hz, width_type: 'q', width: BASS.q, db: bass },
		{ kind: 'high-shelf', hz: TREBLE.hz, width_type: 'q', width: TREBLE.q, db: treble }
	];
}

/** A slider's value on its steps of 0.5 dB within ±`most` (a tie away from zero, never −0). */
export function stepped(x: number, most: number): number {
	const r = Math.sign(x) * Math.round(Math.abs(x) * 2);
	return Math.max(-most, Math.min(most, r / 2)) + 0;
}

/** A value as the window says it: a sign and one decimal where needed ("+2", "−0.5", "0"). */
export function dbWords(db: number): string {
	const r = Math.round(Math.abs(db) * 10) / 10;
	if (r === 0) return '0';
	const text = Number.isInteger(r) ? String(r) : r.toFixed(1);
	return `${db > 0 ? '+' : '−'}${text}`;
}

/** The plot's frame, in its own units: the curve runs from `x0` (20 Hz) to `x1` (20 kHz); 0 dB at `yc`; `hh` per 12 dB. */
export type Frame = { w: number; h: number; x0: number; x1: number; yc: number; hh: number };
/** The player bar's popover and Settings › Sound (as the mockups have them). */
export const SMALL: Frame = { w: 546, h: 176, x0: 30, x1: 536, yc: 88, hh: 76 };
export const LARGE: Frame = { w: 678, h: 220, x0: 40, x1: 664, yc: 110, hh: 96 };

/** Where `hz` is across the plot. */
export const xOf = (fr: Frame, hz: number) => fr.x0 + (Math.log10(hz / 20) / 3) * (fr.x1 - fr.x0);
/** Where `db` is up the plot (within ±12.5, so a value past the range sits on the edge). */
export const yOf = (fr: Frame, db: number) => fr.yc - (Math.max(-12.5, Math.min(12.5, db)) / 12) * fr.hh;
/** The dB at a height of the plot. */
export const dbOfY = (fr: Frame, y: number) => ((fr.yc - y) / fr.hh) * 12;

/** The band whose centre is nearest across the plot to `x`. */
export function bandAt(fr: Frame, x: number): number {
	let best = 0;
	HZ.forEach((hz, j) => {
		if (Math.abs(xOf(fr, hz) - x) < Math.abs(xOf(fr, HZ[best]) - x)) best = j;
	});
	return best;
}

/** A band's slider for a pointer at height `y`: what is heard there is the band and the tones together, so the tones' share
 * at the band is taken off (the handle follows the pointer), then the value is put on its steps. */
export function bandForY(fr: Frame, y: number, band: number, bass: number, treble: number): number {
	const tones = curveAt(ownFilters(new Array(10).fill(0), bass, treble), HZ[band]);
	return stepped(dbOfY(fr, y) - tones, BAND_MOST);
}

/** The curve as a path across the plot, from 20 Hz to 20 kHz in `n` points. */
export function pathOf(fr: Frame, filters: Shape[], n = 160): string {
	let d = '';
	for (let i = 0; i < n; i++) {
		const hz = 20 * Math.pow(1000, i / (n - 1));
		const db = Math.max(-13, Math.min(13, curveAt(filters, hz)));
		const x = fr.x0 + ((fr.x1 - fr.x0) * i) / (n - 1);
		d += `${i ? 'L' : 'M'}${x.toFixed(1)} ${(fr.yc - (db / 12) * fr.hh).toFixed(1)}`;
	}
	return d;
}

/** What is heard at each band's centre: the handles sit there, and the numbers say it. */
export const heardAt = (filters: Shape[]) => HZ.map((hz) => curveAt(filters, hz));

/** Two lists of bands are the same. */
export const sameBands = (a: readonly number[], b: readonly number[]) => a.length === b.length && a.every((v, i) => v === b[i]);

/** The chip of each look: on while the bands are that look's; the look chosen last says ", edited" once the bands moved
 * off it (it is then not on: the spec's "no chip selected"). */
export function chipsOf(eq: Pick<CoreEq, 'looks' | 'look' | 'edited'>): { id: string; name: string; own: boolean; on: boolean; edited: boolean }[] {
	return eq.looks.map((l) => ({ id: l.id, name: eq.edited === l.id ? `${l.name}, edited` : l.name, own: l.own, on: eq.look === l.id, edited: eq.edited === l.id }));
}

/** The line under the curve (spec §4): comparing, off, or how much quieter it plays (none when it needs no room). */
export function truthOf(eq: Pick<CoreEq, 'on' | 'softer_db'>, comparing: boolean): string | null {
	if (comparing) return 'Without the equalizer, at the same loudness';
	if (!eq.on) return 'Equalizer off. You hear the song as it was made.';
	return eq.softer_db >= 0.05 ? `Plays ${eq.softer_db.toFixed(1)} dB quieter so boosts never distort` : null;
}

/** Two changes as one, for a change asked for while another is on its way (the core takes them as one, in its order:
 * reset, look, bands, Bass and Treble): a reset or a look replaces bands asked for before it, a reset also a look and
 * the tones before it; anything else, the later wins. */
export function mergePatch(before: EqPatch | null, next: EqPatch): EqPatch {
	if (!before) return { ...next };
	const out: EqPatch = { ...before };
	if (next.reset) {
		delete out.bands;
		delete out.look;
		delete out.bass;
		delete out.treble;
	}
	if (next.look !== undefined) delete out.bands;
	return { ...out, ...next };
}
