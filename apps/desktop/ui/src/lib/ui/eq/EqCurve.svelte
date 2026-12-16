<!-- The equalizer's curve, which is the control (design B): ten handles on what is heard at the bands, dragged up and down; the
     curve of the ten bands with Bass and Treble, the headphone correction's own curve beside it in cyan. Small (the player
     bar's popover): the values over the handles, and each handle a slider for the keys (arrows, Page Up/Down, Home, End).
     Large (Settings › Sound): a box under each band to type its value in. Held to compare, the curve dims and the flat line
     shows. -->
<script lang="ts">
	import type { EqFilter } from '../../core';
	import { BAND_MOST, HZ, LABELS, LARGE, SMALL, SPOKEN, STEP, bandAt, bandForY, dbWords, heardAt, ownFilters, pathOf, stepped, xOf, yOf, type Frame } from './curve';

	let {
		size = 'small',
		bands,
		bass,
		treble,
		on,
		comparing = false,
		file = [],
		onband,
		ondrag
	}: {
		size?: 'small' | 'large';
		bands: number[];
		bass: number;
		treble: number;
		on: boolean;
		comparing?: boolean;
		/** The correction's filters (from a file), drawn in cyan. */
		file?: EqFilter[];
		/** A band's slider was moved, to `db` (on its steps). */
		onband: (band: number, db: number) => void;
		/** A drag started or ended. */
		ondrag?: (dragging: boolean) => void;
	} = $props();

	const ZERO = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
	const base = $derived(size === 'large' ? LARGE : SMALL);
	/** The plot's width as laid out: the frame follows it, so nothing is stretched. */
	let cw = $state(0);
	const fr: Frame = $derived(cw > 200 ? { ...base, w: cw, x1: cw - (base.w - base.x1) } : base);
	const top = $derived(size === 'large' ? 6 : 22);

	const own = $derived(on ? ownFilters(bands, bass, treble) : ownFilters(ZERO, 0, 0));
	const heard = $derived(heardAt(own));
	const lineD = $derived(pathOf(fr, own));
	const fileD = $derived(on && file.length ? pathOf(fr, file) : '');
	const grid = $derived([12, 6, -6, -12].map((db) => `M${fr.x0} ${yOf(fr, db)}H${fr.x1}`).join(''));
	const rails = $derived(HZ.map((hz) => `M${xOf(fr, hz).toFixed(1)} ${yOf(fr, 12)}V${yOf(fr, -12)}`).join(''));

	let drag = $state<number | null>(null);
	let focused = $state<number | null>(null);
	const active = $derived(drag ?? focused);

	function move(band: number, db: number) {
		const v = stepped(db, BAND_MOST);
		if (v !== bands[band]) onband(band, v);
	}
	function at(e: PointerEvent) {
		const r = (e.currentTarget as Element).getBoundingClientRect();
		return { x: e.clientX - r.left, y: e.clientY - r.top };
	}
	function down(e: PointerEvent) {
		if (e.button > 0) return;
		const p = at(e);
		const band = bandAt(fr, p.x);
		try {
			(e.currentTarget as Element).setPointerCapture(e.pointerId);
		} catch {
			/* a pointer that is gone already */
		}
		drag = band;
		ondrag?.(true);
		move(band, bandForY(fr, p.y, band, bass, treble));
	}
	function moved(e: PointerEvent) {
		if (drag === null) return;
		move(drag, bandForY(fr, at(e).y, drag, bass, treble));
	}
	function up() {
		if (drag === null) return;
		drag = null;
		ondrag?.(false);
	}
	/** A box's value once typed: on its steps, within the range; what cannot be read puts the box back. */
	function typed(band: number, input: HTMLInputElement) {
		const n = Number.parseFloat(input.value.replace('−', '-'));
		if (!Number.isFinite(n)) {
			input.value = String(bands[band]);
			return;
		}
		move(band, n);
		input.value = String(stepped(n, BAND_MOST));
	}
	const bubble = $derived.by(() => {
		if (active === null) return null;
		const x = Math.max(40, Math.min(fr.w - 40, xOf(fr, HZ[active])));
		const y = yOf(fr, heard[active]);
		return { x, y: y > 64 ? y - 60 : y + 20, value: `${dbWords(heard[active])} dB`, hz: SPOKEN[active] };
	});
</script>

<div class="eqc {size}" class:cmp={comparing} class:dragging={drag !== null} bind:clientWidth={cw}>
	{#if size === 'small'}
		<div class="eqc-vals" aria-hidden="true">
			<span class="eqc-unit">dB</span>
			{#each HZ as hz, i (hz)}
				<span class="eqc-v" class:act={active === i} class:zero={Math.abs(heard[i]) < 0.05} style="left: {xOf(fr, hz)}px">{dbWords(heard[i])}</span>
			{/each}
		</div>
	{/if}
	<!-- svelte-ignore a11y_no_static_element_interactions -->
	<svg width={fr.w} height={fr.h} viewBox="0 0 {fr.w} {fr.h}" aria-hidden="true" style="top: {top}px" onpointerdown={down} onpointermove={moved} onpointerup={up} onpointercancel={up} onlostpointercapture={up} oncontextmenu={(e) => e.preventDefault()}>
		<rect x="0" y="0" width={fr.w} height={fr.h} fill="transparent" />
		<path d={grid} class="eqc-grid" />
		<path d={rails} class="eqc-rail" />
		<path d="M{fr.x0} {fr.yc}H{fr.x1}" class="eqc-zero" />
		<path d="{lineD}L{fr.x1} {fr.yc}L{fr.x0} {fr.yc}Z" class="eqc-area" />
		{#if fileD}<path d={fileD} class="eqc-file" />{/if}
		<path d={lineD} class="eqc-line" />
		<path d="M{fr.x0} {fr.yc}H{fr.x1}" class="eqc-flat" />
	</svg>
	<div class="eqc-axis" aria-hidden="true" style="top: {top}px; width: {fr.x0 - 6}px">
		{#each [12, 6, 0, -6, -12] as db (db)}<span style="top: {yOf(fr, db)}px">{db > 0 ? `+${db}` : db < 0 ? `−${-db}` : '0'}</span>{/each}
	</div>
	<div class="eqc-hds" aria-hidden="true" style="top: {top}px; height: {fr.h}px">
		{#each HZ as hz, i (hz)}
			<span class="eqc-h" class:act={active === i} style="left: {xOf(fr, hz)}px; top: {yOf(fr, heard[i])}px"></span>
		{/each}
		{#if bubble}
			<div class="eqc-bub" style="left: {bubble.x}px; top: {bubble.y}px"><b>{bubble.value}</b><span>{bubble.hz}</span></div>
		{/if}
	</div>
	<div class="eqc-hz" aria-hidden="true" style="top: {top + fr.h + 2}px">
		<span class="eqc-unit">Hz</span>
		{#each HZ as hz, i (hz)}<span style="left: {xOf(fr, hz)}px">{LABELS[i]}</span>{/each}
	</div>
	{#if comparing}<span class="eqc-badge">EQ off · same loudness</span>{/if}
	{#if size === 'small'}
		<div class="eqc-keys">
			{#each HZ as hz, i (hz)}
				<input
					type="range"
					min={-BAND_MOST}
					max={BAND_MOST}
					step={STEP}
					value={bands[i]}
					aria-label={SPOKEN[i]}
					aria-valuetext="{dbWords(bands[i])} dB"
					oninput={(e) => move(i, Number(e.currentTarget.value))}
					onfocus={() => (focused = i)}
					onblur={() => (focused = null)}
				/>
			{/each}
		</div>
	{:else}
		<div class="eqc-nums" style="top: {top + fr.h + 26}px">
			<span class="eqc-unit" aria-hidden="true">dB</span>
			{#each HZ as hz, i (hz)}
				<input
					class="eqc-num"
					class:act={active === i}
					type="number"
					inputmode="decimal"
					min={-BAND_MOST}
					max={BAND_MOST}
					step={STEP}
					value={bands[i]}
					aria-label="{SPOKEN[i]}, dB"
					style="left: {xOf(fr, hz) - 27}px"
					onchange={(e) => typed(i, e.currentTarget)}
					onfocus={() => (focused = i)}
					onblur={() => (focused = null)}
				/>
			{/each}
		</div>
	{/if}
</div>

<style>
	.eqc { position: relative; box-sizing: border-box; border-radius: 14px; background: rgb(255 255 255 / 0.03); border: 1px solid var(--wp-line); overflow: hidden; font-variant-numeric: tabular-nums; }
	.eqc.small { height: 222px; }
	.eqc.large { height: 290px; background: rgb(255 255 255 / 0.025); overflow: visible; }
	@media (prefers-color-scheme: light) { .eqc, .eqc.large { background: rgb(124 58 237 / 0.03); } }
	.small:has(input:focus-visible) { outline: 2px solid var(--acc-text); outline-offset: 2px; }
	svg { position: absolute; left: 0; display: block; touch-action: none; cursor: ns-resize; user-select: none; -webkit-user-select: none; }
	.eqc-grid { stroke: var(--wp-line); stroke-width: 1; }
	.eqc-rail { stroke: var(--wp-line); stroke-width: 1; opacity: 0.8; }
	.eqc-zero { stroke: color-mix(in srgb, var(--wp-text) 24%, transparent); stroke-width: 1; stroke-dasharray: 3 4; }
	.eqc-area { fill: color-mix(in srgb, var(--acc) 16%, transparent); }
	.eqc-line { fill: none; stroke: var(--acc-text); stroke-width: 2.5; stroke-linejoin: round; stroke-linecap: round; }
	.eqc-file { fill: none; stroke: var(--cyan-light); stroke-width: 1.5; opacity: 0.6; }
	.eqc-flat { stroke: var(--wp-text); stroke-width: 2; opacity: 0; }
	.eqc-area, .eqc-line, .eqc-file, .eqc-flat { transition: opacity 0.2s; }
	.cmp .eqc-area, .cmp .eqc-line { opacity: 0.28; }
	.cmp .eqc-file { opacity: 0.2; }
	.cmp .eqc-flat { opacity: 1; }
	.cmp .eqc-h { opacity: 0.3; }

	.eqc-vals, .eqc-hz { position: absolute; left: 0; right: 0; height: 16px; font: 400 11px/16px var(--font-body); color: var(--wp-text-2); }
	.eqc-vals { top: 4px; }
	.eqc-vals span, .eqc-hz span { position: absolute; transform: translateX(-50%); white-space: nowrap; }
	.eqc-vals .eqc-v { font: 500 11px/16px var(--font-display); color: var(--wp-text); }
	.eqc-v.zero { color: var(--wp-text-2); }
	.eqc-v.act { color: var(--wp-text); font-weight: 700; }
	.eqc .eqc-unit { left: 0; width: 24px; transform: none; text-align: right; color: var(--wp-text-2); font: 400 11px/16px var(--font-body); }
	.large .eqc-unit { width: 32px; }
	.eqc-axis { position: absolute; left: 0; pointer-events: none; font: 500 11px/1 var(--font-display); color: var(--wp-text-2); }
	.eqc-axis span { position: absolute; right: 0; transform: translateY(-50%); }

	.eqc-hds { position: absolute; left: 0; right: 0; pointer-events: none; }
	.eqc-h { position: absolute; width: 14px; height: 14px; transform: translate(-50%, -50%); box-sizing: border-box; border-radius: 50%; background: var(--wp-field); border: 2.5px solid var(--acc-text); transition: top 0.35s cubic-bezier(0.2, 0.8, 0.2, 1), width 0.15s, height 0.15s, opacity 0.2s; }
	.dragging .eqc-h { transition: width 0.15s, height 0.15s, opacity 0.2s; }
	.eqc-h.act { width: 20px; height: 20px; background: var(--acc); border-color: #fff; box-shadow: 0 0 0 6px color-mix(in srgb, var(--acc) 28%, transparent); }
	.eqc-bub { position: absolute; transform: translateX(-50%); padding: 6px 10px; border-radius: 10px; background: var(--wp-main, #0d0d18); border: 1px solid var(--wp-line-2); box-shadow: 0 8px 24px rgb(0 0 0 / 0.5); text-align: center; white-space: nowrap; }
	.large .eqc-bub { background: var(--wp-field); }
	.eqc-bub b { display: block; font: 700 15px/18px var(--font-display); color: var(--wp-text); }
	.eqc-bub span { display: block; font: 400 11px/14px var(--font-body); color: var(--wp-text-2); }
	.eqc-badge { position: absolute; top: 30px; left: 50%; transform: translateX(-50%); pointer-events: none; padding: 4px 12px; border-radius: 999px; background: color-mix(in srgb, var(--wp-main, #0d0d18) 92%, transparent); border: 1px solid var(--wp-line-2); font: 500 12px/1.4 var(--font-body); color: var(--wp-text); white-space: nowrap; }
	.large .eqc-badge { top: 14px; }

	.eqc-keys { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
	.eqc-nums { position: absolute; left: 0; right: 0; height: 32px; }
	.eqc-nums .eqc-unit { position: absolute; line-height: 32px; }
	.eqc-num { position: absolute; top: 0; width: 54px; height: 32px; box-sizing: border-box; padding: 0 4px; border-radius: 8px; background: var(--wp-field); border: 1px solid var(--wp-line-2); color: var(--wp-text); font: 500 13px/1 var(--font-display); text-align: center; -moz-appearance: textfield; appearance: textfield; }
	.eqc-num::-webkit-inner-spin-button, .eqc-num::-webkit-outer-spin-button { -webkit-appearance: none; margin: 0; }
	.eqc-num:focus { outline: none; border-color: var(--acc-text); box-shadow: 0 0 0 3px color-mix(in srgb, var(--acc-text) 30%, transparent); }
	.eqc-num.act { color: var(--wp-text); }
	@media (prefers-reduced-motion: reduce) { .eqc-h, .eqc-area, .eqc-line, .eqc-file, .eqc-flat { transition: none; } }
</style>
