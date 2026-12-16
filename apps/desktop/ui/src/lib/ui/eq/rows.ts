// Settings › Sound's lists: every filter the equalizer runs (Advanced), and each output's own equalizer.
import type { EqFilter, EqOutput } from '../../core';
import type { IconName } from '../icons';
import { outName } from '../equalizer';
import { HZ, LABELS } from './curve';

const KINDS: Record<EqFilter['kind'], string> = { peak: 'Peak', 'low-shelf': 'Low shelf', 'high-shelf': 'High shelf' };

/** A number with at most `most` decimals, no trailing zeros. */
const short = (x: number, most: number) => String(Math.round(x * 10 ** most) / 10 ** most + 0);

/** A gain as the list says it: a sign and one decimal ("+3.8", "−2.0", "0.0"). */
export const gainWords = (db: number) => (db > 0.04 ? '+' : db < -0.04 ? '−' : '') + Math.abs(db).toFixed(1);

/** A filter's row: where it comes from (a band, Bass, Treble, the file by its name), its type, frequency, gain and width, and
 * all of it in a sentence for a screen reader. */
export function filterRow(f: EqFilter, fileName: string) {
	const band = f.from === 'band' ? HZ.indexOf(f.hz as (typeof HZ)[number]) : -1;
	const from = f.from === 'band' ? `Curve ${band >= 0 ? LABELS[band] : ''}`.trim() : f.from === 'bass' ? 'Bass' : f.from === 'treble' ? 'Treble' : fileName;
	const width = f.width_type === 'q' ? f.width.toFixed(2) : f.width_type === 'octaves' ? `${short(f.width, 3)} oct` : `slope ${short(f.width, 3)}`;
	const hz = short(f.hz, 2);
	const gain = gainWords(f.db);
	const type = KINDS[f.kind];
	const spokenWidth = f.width_type === 'q' ? `Q ${width}` : width;
	return { from, file: f.from === 'file', type, hz, gain, width, say: `${from}: ${type}, ${hz} Hz, ${gain} dB, ${spokenWidth}` };
}

const HEADPHONES = /head(phone|set)|earphone|earbud|buds|airpods|wh-|wf-/i;

/** An output in the list of outputs: its name, a line of what it keeps (on or off), and an icon for what it likely is. */
export function outputLine(o: EqOutput): { name: string; sub: string; icon: IconName } {
	const name = outName({ name: o.name, description: o.description });
	const sub = o.on ? (o.describe ?? 'Flat') : o.describe ? `Equalizer off · keeps ${o.describe}` : 'Equalizer off';
	return { name, sub, icon: HEADPHONES.test(name) ? 'headphones' : 'volume_up' };
}
