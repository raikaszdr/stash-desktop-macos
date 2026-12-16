import { describe, expect, it } from 'vitest';
import { BUILT_IN_LOOKS, type CoreEq } from '../../core';
import {
	BAND_MOST,
	HZ,
	LARGE,
	SMALL,
	bandAt,
	bandForY,
	chipsOf,
	coefficients,
	curveAt,
	dbWords,
	heardAt,
	mergePatch,
	ownFilters,
	pathOf,
	solve,
	stepped,
	truthOf,
	xOf,
	yOf
} from './curve';
import { holdToCompare } from './compare';
import vectors from '../../../../../../../crates/stash-core/tests/fixtures/eq-vectors.json?raw';

// The shared vectors the core exports (crates/stash-core/tests/fixtures/eq-vectors.json): the window draws what the core
// plays only if its maths is the core's.
const V = JSON.parse(vectors);
const GRID: number[] = V.cases.grid_hz;

const close = (a: number[], b: number[], within: number) => {
	expect(a.length).toBe(b.length);
	a.forEach((x, i) => expect(Math.abs(x - b[i]), `at ${i}: ${x} and ${b[i]}`).toBeLessThanOrEqual(within * Math.max(1, Math.abs(b[i]))));
};

describe('the curve is the core’s (eq-vectors.json v2)', () => {
	it('is the version the core exports', () => {
		expect(V.version).toBe(2);
		expect(V.graphic_solve.hz).toEqual([...HZ]);
	});
	it('the solve gives each slider set the core’s gains, and what is heard at the bands', () => {
		expect(V.graphic_solve.list.length).toBeGreaterThan(20);
		for (const set of V.graphic_solve.list) {
			close(solve(set.targets), set.gains, 1e-9);
			close(heardAt(ownFilters(set.targets, 0, 0)), set.heard_db, 1e-9);
		}
	});
	it('the whole curve on the grid, for the bands and for Bass and Treble', () => {
		for (const set of V.graphic_solve.list) close(GRID.map((hz) => curveAt(ownFilters(set.targets, 0, 0), hz)), set.response_db, 1e-9);
		for (const pair of V.tone.list) close(GRID.map((hz) => curveAt(ownFilters(new Array(10).fill(0), pair.bass, pair.treble), hz)), pair.response_db, 1e-9);
	});
	it('Bass and Treble are the core’s shelves, at every rate', () => {
		for (const pair of V.tone.list)
			for (const shelf of pair.shelves)
				for (const [rate, want] of Object.entries(shelf.b0_b1_b2_a1_a2_by_rate as Record<string, number[]>)) {
					const c = coefficients(shelf, Number(rate));
					const a0 = c.den[0];
					close([c.num[0] / a0, c.num[1] / a0, c.num[2] / a0, c.den[1] / a0, c.den[2] / a0], want, 1e-12);
				}
	});
	it('the built-in looks are the core’s, in its order', () => {
		expect(BUILT_IN_LOOKS.map(({ id, name, bands }) => ({ id, name, bands }))).toEqual(V.looks.built_in);
	});
	it('all-zero sliders are all-zero gains, exactly', () => {
		expect(solve(new Array(10).fill(0))).toEqual(new Array(10).fill(0));
	});
});

describe('values on their steps, and in words', () => {
	it('steps of 0.5 dB, a tie away from zero, within the range, never −0', () => {
		expect(stepped(1.24, 12)).toBe(1);
		expect(stepped(1.25, 12)).toBe(1.5);
		expect(stepped(-1.25, 12)).toBe(-1.5);
		expect(stepped(13, 12)).toBe(12);
		expect(stepped(-7, 6)).toBe(-6);
		expect(Object.is(stepped(-0.1, 12), 0)).toBe(true);
	});
	it('a sign and one decimal where needed', () => {
		expect(dbWords(2)).toBe('+2');
		expect(dbWords(-0.5)).toBe('−0.5');
		expect(dbWords(0.04)).toBe('0');
		expect(dbWords(-0.04)).toBe('0');
		expect(dbWords(3.96)).toBe('+4');
		expect(dbWords(-12)).toBe('−12');
	});
});

describe('the handles', () => {
	it('a pointer picks the band whose centre is nearest across the plot', () => {
		for (const fr of [SMALL, LARGE]) {
			HZ.forEach((hz, j) => expect(bandAt(fr, xOf(fr, hz))).toBe(j));
			expect(bandAt(fr, 0)).toBe(0);
			expect(bandAt(fr, fr.w)).toBe(9);
			// Halfway between 1k and 2k, a hair to the right, is 2k's.
			expect(bandAt(fr, (xOf(fr, 1000) + xOf(fr, 2000)) / 2 + 0.01)).toBe(6);
		}
	});
	it('the handle follows the pointer: what is heard at the band is where the pointer is, the tones included', () => {
		for (const [bass, treble] of [
			[0, 0],
			[4, 0],
			[0, -3],
			[6, 6]
		]) {
			for (const band of [0, 5, 9]) {
				const tones = curveAt(ownFilters(new Array(10).fill(0), bass, treble), HZ[band]);
				for (const want of [-6, 2.5, 9]) {
					// Where the pointer is for that much heard (yOf would hold a handle past ±12.5 dB on the edge).
					const y = SMALL.yc - ((want + tones) / 12) * SMALL.hh;
					expect(bandForY(SMALL, y, band, bass, treble)).toBe(stepped(want, BAND_MOST));
				}
			}
		}
	});
	it('a pointer above or below the plot holds the band at its end', () => {
		expect(bandForY(SMALL, -200, 3, 0, 0)).toBe(12);
		expect(bandForY(SMALL, 900, 3, 0, 0)).toBe(-12);
	});
	it('a handle past the plot’s range sits on its edge', () => {
		expect(yOf(SMALL, 20)).toBe(yOf(SMALL, 12.5));
		expect(yOf(SMALL, 0)).toBe(SMALL.yc);
		expect(yOf(LARGE, -12)).toBe(LARGE.yc + LARGE.hh);
	});
	it('flat is a straight line at 0 dB', () => {
		const d = pathOf(LARGE, ownFilters(new Array(10).fill(0), 0, 0), 5);
		expect(d).toBe('M40.0 110.0L196.0 110.0L352.0 110.0L508.0 110.0L664.0 110.0');
	});
	it('the handles sit on what is heard: a look’s own values, the solve making the slider what is heard', () => {
		const warm = BUILT_IN_LOOKS[2].bands;
		heardAt(ownFilters(warm, 0, 0)).forEach((db, j) => expect(Math.abs(db - warm[j])).toBeLessThan(0.01));
	});
});

const eq = (over: Partial<CoreEq> = {}): Pick<CoreEq, 'looks' | 'look' | 'edited' | 'on' | 'softer_db'> => ({
	looks: [...BUILT_IN_LOOKS, { id: 'my-1', name: 'Mine', bands: [1, 1, 1, 1, 1, 1, 1, 1, 1, 1], own: true }],
	look: 'flat',
	edited: null,
	on: true,
	softer_db: 0,
	...over
});

describe('the looks’ chips', () => {
	it('the look the bands are is on', () => {
		const chips = chipsOf(eq({ look: 'warm' }));
		expect(chips.filter((c) => c.on).map((c) => c.id)).toEqual(['warm']);
		expect(chips.map((c) => c.name)).toEqual(['Flat', 'Bass', 'Warm', 'Bright', 'Vocal', 'Quiet listening', 'Mine']);
		expect(chips.at(-1)?.own).toBe(true);
	});
	it('once a band moves off the look, no chip is on, and the look chosen last says so', () => {
		const chips = chipsOf(eq({ look: null, edited: 'warm' }));
		expect(chips.some((c) => c.on)).toBe(false);
		expect(chips[2]).toMatchObject({ name: 'Warm, edited', edited: true, on: false });
	});
});

describe('the line under the curve', () => {
	it('says the room, off, or comparing, in the spec’s words', () => {
		expect(truthOf(eq({ softer_db: 5.531 }), false)).toBe('Plays 5.5 dB quieter so boosts never distort');
		expect(truthOf(eq({ softer_db: 0 }), false)).toBeNull();
		expect(truthOf(eq({ on: false, softer_db: 3 }), false)).toBe('Equalizer off. You hear the song as it was made.');
		expect(truthOf(eq({ softer_db: 3 }), true)).toBe('Without the equalizer, at the same loudness');
	});
});

describe('changes on their way are joined', () => {
	it('the later value wins', () => {
		expect(mergePatch(null, { bands: [1] })).toEqual({ bands: [1] });
		expect(mergePatch({ bands: [1], bass: 2 }, { bands: [2] })).toEqual({ bands: [2], bass: 2 });
		expect(mergePatch({ on: true }, { on: false })).toEqual({ on: false });
	});
	it('a look replaces bands asked for before it, and bands after a look keep the look (it is then edited)', () => {
		expect(mergePatch({ bands: [1], treble: 1 }, { look: 'warm' })).toEqual({ look: 'warm', treble: 1 });
		expect(mergePatch({ look: 'warm' }, { bands: [3] })).toEqual({ look: 'warm', bands: [3] });
	});
	it('a reset replaces the bands, the look and the tones before it, and keeps what comes after', () => {
		expect(mergePatch({ bands: [1], look: 'bass', bass: 3, treble: -2, on: true }, { reset: true })).toEqual({ on: true, reset: true });
		expect(mergePatch({ reset: true }, { bass: 2 })).toEqual({ reset: true, bass: 2 });
		expect(mergePatch({ reset: true }, { look: 'vocal' })).toEqual({ reset: true, look: 'vocal' });
	});
});

describe('hold to compare', () => {
	it('one “held” for a press, one “let go” however it ends', () => {
		const sent: boolean[] = [];
		const hold = holdToCompare((held) => sent.push(held));
		hold.down();
		hold.down(); // a key's repeat, or the pointer and a key at once
		expect(hold.held).toBe(true);
		hold.up();
		hold.up(); // pointerup, then the lost capture, then the blur
		expect(hold.held).toBe(false);
		hold.down();
		hold.up();
		expect(sent).toEqual([true, false, true, false]);
	});
	it('let go without a press sends nothing', () => {
		const sent: boolean[] = [];
		holdToCompare((held) => sent.push(held)).up();
		expect(sent).toEqual([]);
	});
});
