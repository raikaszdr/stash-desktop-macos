import { describe, expect, it } from 'vitest';
import { filterRow, gainWords, outputLine } from './rows';

describe('the filters list (Settings › Sound › Advanced)', () => {
	it('a band, Bass, Treble and the file’s, each said where it comes from', () => {
		expect(filterRow({ from: 'band', kind: 'peak', hz: 31.25, width_type: 'q', width: Math.SQRT2, db: 3.7968 }, 'HD 650')).toEqual({
			from: 'Curve 31',
			file: false,
			type: 'Peak',
			hz: '31.25',
			gain: '+3.8',
			width: '1.41',
			say: 'Curve 31: Peak, 31.25 Hz, +3.8 dB, Q 1.41'
		});
		expect(filterRow({ from: 'bass', kind: 'low-shelf', hz: 105, width_type: 'q', width: 0.71, db: -4 }, 'HD 650')).toMatchObject({ from: 'Bass', type: 'Low shelf', gain: '−4.0' });
		expect(filterRow({ from: 'treble', kind: 'high-shelf', hz: 6000, width_type: 'q', width: 0.71, db: 0 }, 'HD 650')).toMatchObject({ from: 'Treble', gain: '0.0' });
		expect(filterRow({ from: 'file', kind: 'peak', hz: 1327.4, width_type: 'octaves', width: 1.5, db: 3.3 }, 'HD 650')).toMatchObject({ from: 'HD 650', file: true, hz: '1327.4', width: '1.5 oct', say: 'HD 650: Peak, 1327.4 Hz, +3.3 dB, 1.5 oct' });
		expect(filterRow({ from: 'file', kind: 'high-shelf', hz: 10000, width_type: 'slope', width: 0.9, db: 4.9 }, 'HD 650').width).toBe('slope 0.9');
	});
	it('a gain with its sign and one decimal', () => {
		expect(gainWords(0.04)).toBe('0.0');
		expect(gainWords(-0.06)).toBe('−0.1');
		expect(gainWords(12)).toBe('+12.0');
	});
});

describe('each output’s own equalizer', () => {
	it('on: what it keeps; off: that it is off, and what it would put back', () => {
		expect(outputLine({ name: 'wasapi/{a}', description: 'Headphones (WH-1000XM5)', on: true, describe: 'Warm, bass +2', in_use: true })).toEqual({ name: 'Headphones (WH-1000XM5)', sub: 'Warm, bass +2', icon: 'headphones' });
		expect(outputLine({ name: 'wasapi/{b}', description: 'Speakers (Realtek Audio)', on: true, describe: null, in_use: false })).toEqual({ name: 'Speakers (Realtek Audio)', sub: 'Flat', icon: 'volume_up' });
		expect(outputLine({ name: 'wasapi/{c}', description: 'USB DAC', on: false, describe: 'Bass', in_use: false }).sub).toBe('Equalizer off · keeps Bass');
		expect(outputLine({ name: 'wasapi/{c}', description: 'USB DAC', on: false, describe: null, in_use: false }).sub).toBe('Equalizer off');
		expect(outputLine({ name: 'auto', description: 'Autoselect device', on: false, describe: null, in_use: true }).name).toBe('The system’s choice');
	});
});
