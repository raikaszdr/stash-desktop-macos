<!-- Settings › Sound: the output, even volume and tuning; the equalizer of the output in use (design B, the mockup's
     DesktopSettings: the large curve with a box for each band, the looks, Bass and Treble, the headphone correction); each
     output's own equalizer; and under Advanced, every filter it runs (an Equalizer APO file in and out) and exclusive mode. -->
<script lang="ts">
	import { TUNINGS } from '../../lib/ui/speed';
	import { untrack } from 'svelte';
	import { player } from '../../lib/app';
	import * as core from '../../lib/core';
	import { trouble } from '../../lib/desktop/folders.svelte';
	import Icon from '../../lib/ui/Icon.svelte';
	import { eqTrouble, outName } from '../../lib/ui/equalizer';
	import CompareButton from '../../lib/ui/eq/CompareButton.svelte';
	import EqCorrection from '../../lib/ui/eq/EqCorrection.svelte';
	import EqCurve from '../../lib/ui/eq/EqCurve.svelte';
	import EqLooks from '../../lib/ui/eq/EqLooks.svelte';
	import EqTones from '../../lib/ui/eq/EqTones.svelte';
	import SaveLook from '../../lib/ui/eq/SaveLook.svelte';
	import { truthOf } from '../../lib/ui/eq/curve';
	import { filterRow, outputLine } from '../../lib/ui/eq/rows';
	import { EqLive } from '../../lib/ui/eq/live.svelte';
	import { outputSentence } from '../../lib/ui/signal';
	import { S } from '../../lib/ui/state.svelte';
	import { prefs, readOuts } from './prefs.svelte';

	const now = $derived(outputSentence(S.v.signal));
	const RG = [
		['off', 'Off'],
		['track', 'By song'],
		['album', 'By album']
	] as const;

	const outs = $derived(prefs.outs);
	let outTrouble = $state<string | null>(null);
	async function chooseOut(name: string) {
		outTrouble = null;
		try {
			prefs.outs = await core.setDevice(name);
			// The equalizer shown is the new output's at once, not at the next look.
			player.refresh();
		} catch (e) {
			outTrouble = trouble(e);
			void readOuts();
		}
	}
	/** An output's name in the picker. */
	const deviceName = (d: core.Device) => (d.name === 'auto' ? 'System default' : outName(d));

	const eq = $derived(S.v.eq);
	const live = new EqLive();
	$effect(() => {
		const said = S.v.eq;
		untrack(() => live.settle(said));
	});
	$effect(() => () => live.destroy());
	let naming = $state(false);

	const eqFor = $derived(eq.output.name === 'auto' ? 'For the system’s choice, the output in use' : `For ${outName(eq.output)}, the output in use`);
	const truth = $derived(truthOf({ on: live.on, softer_db: eq.softer_db }, live.comparing));
	const eqAlert = $derived(eqTrouble(eq.trouble));
	const fileFilters = $derived(eq.filters.filter((f) => f.from === 'file'));
	const rows = $derived(eq.filters.map((f) => filterRow(f, eq.correction?.name ?? 'File')));

	/** Advanced: what the last file in or out did, in a line. */
	let filesSay = $state<{ text: string; trouble: boolean } | null>(null);
	let picking = $state(false);
	async function importFile() {
		if (picking) return;
		picking = true;
		filesSay = null;
		try {
			if (await player.eqFromFile()) filesSay = { text: S.v.eq.correction?.summary ?? 'Read.', trouble: false };
		} catch (e) {
			filesSay = { text: trouble(e), trouble: true };
		} finally {
			picking = false;
		}
	}
	async function exportFile() {
		filesSay = null;
		try {
			const path = await player.exportEq();
			if (path) filesSay = { text: `Saved as ${path}`, trouble: false };
		} catch (e) {
			filesSay = { text: trouble(e), trouble: true };
		}
	}
</script>

{#if !S.v.available}
	<div class="set-card">
		<div class="set-na" role="status">
			<b>No sound</b>
			<span>{S.v.reason ?? 'The player isn’t available'}</span>
		</div>
	</div>
{:else}
	<div class="set-card">
		{#if outs && outs.devices.length > 1}
			<div class="set-row">
				<div class="set-lab">
					<label class="set-name" for="out-pick">Output</label>
					{#if outs.missing}<span class="set-sub" role="status">{outs.missing.description || 'Your output'} isn’t connected. Using the default.</span>{/if}
					{#if outTrouble}<span class="set-sub set-trouble" role="alert">{outTrouble}</span>{/if}
				</div>
				{#key outs}
					<select id="out-pick" class="dev-input set-select" onchange={(e) => chooseOut(e.currentTarget.value)}>
						{#each outs.devices as d (d.name)}<option value={d.name} selected={outs.device === d.name}>{deviceName(d)}</option>{/each}
					</select>
				{/key}
			</div>
		{/if}
		<div class="set-row">
			<div class="set-lab"><span class="set-name" id="rg-l">Even out volume</span></div>
			<div class="seg" role="group" aria-labelledby="rg-l">
				{#each RG as [mode, label] (mode)}
					<button type="button" class="seg-i" aria-pressed={S.v.replaygain === mode} onclick={() => player.setReplaygain(mode)}>{label}</button>
				{/each}
			</div>
		</div>
		<!-- Tuning (Android's Settings › Audio): the A songs are heard at; any other value is set from the speed button. Not shown while the core does not offer it. -->
		{#if S.v.tuningAvailable}
		<div class="set-row">
			<div class="set-lab">
				<span class="set-name" id="tune-l">Tuning</span>
				<span class="set-sub">{S.v.tuning === 440 ? 'As recorded (A = 440 Hz).' : S.v.tuning < 440 ? `A = ${S.v.tuning} Hz: a little lower in pitch. Same speed.` : `A = ${S.v.tuning} Hz: a little higher in pitch. Same speed.`}</span>
			</div>
			<div class="seg" role="group" aria-labelledby="tune-l">
				{#each TUNINGS as hz (hz)}
					<button type="button" class="seg-i" aria-pressed={S.v.tuning === hz} onclick={() => player.setTuning(hz)}>{hz === 440 ? 'Standard' : hz}</button>
				{/each}
			</div>
		</div>
		{/if}
	</div>

	<section class="set-card" aria-labelledby="eq-l">
		<div class="set-row eq-head">
			<div class="set-lab">
				<h2 class="set-name" id="eq-l">Equalizer</h2>
				<span class="set-sub">{eqFor}</span>
			</div>
			<button type="button" class="sw" role="switch" aria-checked={eq.on} aria-labelledby="eq-l" onclick={() => live.setOn(!eq.on)}><i></i></button>
		</div>
		<div class="eq-looks"><EqLooks {live} /></div>
		<div class="eq-plot">
			<EqCurve size="large" bands={live.bands} bass={live.bass} treble={live.treble} on={live.on} comparing={live.comparing} file={fileFilters} onband={(i, db) => live.setBand(i, db)} ondrag={(d) => live.dragging(d)} />
		</div>
		<div class="eq-truth">
			<div class="eq-tx">
				<p role="status">{truth ?? ''}</p>
				{#if live.on && !live.comparing}<p class="eq-note"><Icon name="info" />Not bit-perfect while the equalizer is on</p>{/if}
			</div>
			<CompareButton {live} />
			{#if !naming}<button type="button" class="btn ghost" onclick={() => live.reset()}>Reset</button>{/if}
			<SaveLook {live} bind:naming />
		</div>
		<div class="eq-two">
			<EqTones {live} id="eq-tone" size="large" />
			<div id="corr-l"><EqCorrection {live} size="large" removable /></div>
		</div>
		{#if eqAlert || eq.reopen_at_pause}
			<div class="set-row set-note">
				{#if eq.reopen_at_pause}<p class="set-sub" role="status">Bit-perfect again after the next pause</p>{/if}
				{#if eqAlert}<p class="set-sub set-trouble" role="alert">{eqAlert}</p>{/if}
			</div>
		{/if}
	</section>

	{#if eq.outputs.length > 1}
		<section class="set-card" aria-labelledby="out-l">
			<div class="eq-outs-h">
				<h2 class="set-name" id="out-l">Each output keeps its own</h2>
				<p class="set-sub">Stash puts an output’s equalizer back whenever you play through it.</p>
			</div>
			{#each eq.outputs as o (o.name)}
				{@const line = outputLine(o)}
				<div class="eq-out">
					<span class="eq-out-i"><Icon name={line.icon} /></span>
					<span class="eq-out-t">
						<span class="eq-out-n"><span class="ell">{line.name}</span>{#if o.in_use}<span class="eq-tag">In use</span>{/if}</span>
						<span class="ell set-sub">{line.sub}</span>
					</span>
					<button type="button" class="sw" role="switch" aria-checked={o.on} aria-label="Equalizer for {line.name}" onclick={() => player.setOutputEq(o.name, !o.on)}><i></i></button>
				</div>
			{/each}
		</section>
	{/if}

	<details class="set-card set-more">
		<summary><span>Advanced</span><Icon name="expand_more" class="ic set-chev" /></summary>
		<div class="eq-flt">
			<div class="eq-flt-h">
				<div class="set-lab">
					<h2 class="set-name" id="flt-l">Filters</h2>
					<span class="set-sub">Every filter the equalizer runs, in order. Bring in an Equalizer APO file for your headphones, or save all of it as one.</span>
					{#if filesSay}<span class="set-sub" class:set-trouble={filesSay.trouble} role={filesSay.trouble ? 'alert' : 'status'}>{filesSay.text}</span>{/if}
				</div>
				<div class="set-ctl">
					<button type="button" class="btn ghost" disabled={picking} onclick={importFile}><Icon name="arrow_downward" />Import Equalizer APO file</button>
					<button type="button" class="btn ghost" onclick={exportFile}><Icon name="arrow_upward" />Export</button>
				</div>
			</div>
			<div class="frow fhead" aria-hidden="true"><span>From</span><span>Type</span><span>Frequency, Hz</span><span>Gain, dB</span><span>Q</span></div>
			<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
			<div class="fbox" class:off={!eq.on} tabindex="0" role="region" aria-labelledby="flt-l">
				<div role="list" aria-label="Filters from the curve, Bass, Treble and the file">
					{#each rows as r, i (i)}
						<div class="frow" role="listitem">
							<span class="sr">{r.say}</span>
							<span aria-hidden="true"><span class="ftag" class:file={r.file}>{r.from}</span></span>
							<span class="ro" aria-hidden="true">{r.type}</span>
							<span class="ro" aria-hidden="true">{r.hz}</span>
							<span class="ro" aria-hidden="true">{r.gain}</span>
							<span class="ro" aria-hidden="true">{r.width}</span>
						</div>
					{/each}
				</div>
			</div>
			<div class="eq-flt-f">
				{#if eq.correction}<button type="button" class="btn ghost" onclick={() => player.setEq({ correction: null })}><Icon name="close" />Remove the file’s filters</button>{/if}
				<p class="set-sub">{eq.on ? (eq.correction ? 'The file’s filters add to the curve above.' : 'The curve, Bass and Treble, as they play.') : 'The equalizer is off, so none of these run.'}</p>
			</div>
		</div>
		<div class="set-row">
			<div class="set-lab">
				<span class="set-name" id="ex-l">Exclusive mode</span>
				<span class="set-sub">Bit-perfect output; other apps go silent</span>
				{#if now}<span class="set-sub" role="status">{now}</span>{/if}
			</div>
			<button type="button" class="sw" role="switch" aria-checked={S.v.exclusive} aria-labelledby="ex-l" onclick={() => player.setExclusive(!S.v.exclusive)}><i></i></button>
		</div>
	</details>
{/if}

<style>
	h2.set-name { margin: 0; }
	.eq-looks { padding: 14px 20px; }
	.eq-plot { padding: 8px 20px 14px; }
	.eq-truth { display: flex; align-items: center; gap: 12px; min-height: 68px; box-sizing: border-box; padding: 8px 16px 8px 20px; flex-wrap: wrap; }
	.eq-tx { flex: 1 1 220px; min-width: 0; }
	.eq-tx p { margin: 0; font: 400 13px/18px var(--font-body); color: var(--wp-text); }
	.eq-tx .eq-note { margin-top: 2px; display: flex; align-items: center; gap: 5px; font-size: 12px; line-height: 16px; color: var(--wp-text-2); }
	.eq-note :global(.ic) { width: 14px; height: 14px; flex: none; fill: currentColor; }
	.eq-two { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 24px; align-items: center; min-height: 104px; box-sizing: border-box; padding: 12px 16px 12px 20px; }
	@media (max-width: 760px) { .eq-two { grid-template-columns: minmax(0, 1fr); } }

	.eq-outs-h { display: grid; gap: 2px; padding: 12px 16px 12px 20px; }
	.eq-out { display: flex; align-items: center; gap: 14px; min-height: 56px; box-sizing: border-box; padding: 8px 16px 8px 20px; }
	.eq-out-i { display: grid; place-items: center; width: 32px; height: 32px; flex: none; border-radius: 8px; background: var(--wp-field); color: var(--wp-text-2); }
	.eq-out-i :global(.ic) { width: 18px; height: 18px; }
	.eq-out-t { flex: 1; min-width: 0; display: grid; gap: 1px; }
	.eq-out-n { display: flex; align-items: center; gap: 8px; min-width: 0; font: 500 14px/18px var(--font-body); color: var(--wp-text); }
	.ell { min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
	.eq-out .set-sub { font-size: 12px; line-height: 16px; }
	.eq-tag { display: inline-block; flex: none; max-width: 100%; box-sizing: border-box; padding: 0 8px; border-radius: 999px; font: 600 11px/20px var(--font-body); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; background: color-mix(in srgb, var(--acc) 16%, transparent); color: var(--acc-text); }

	.eq-flt { display: grid; }
	.eq-flt-h { display: flex; flex-wrap: wrap; align-items: center; gap: 12px 24px; padding: 12px 16px 12px 20px; border-bottom: 1px solid var(--wp-line); }
	.eq-flt-h .set-lab { flex: 1 1 260px; }
	.frow { position: relative; display: grid; grid-template-columns: 118px 112px minmax(0, 1fr) 92px 76px; column-gap: 10px; align-items: center; height: 40px; padding: 0 16px 0 20px; }
	.fhead { height: 36px; font: 600 11px/1 var(--font-body); letter-spacing: 0.06em; text-transform: uppercase; color: var(--wp-text-2); border-bottom: 1px solid var(--wp-line); }
	.fbox { height: 180px; overflow-y: auto; scrollbar-width: thin; }
	.fbox.off { opacity: 0.5; }
	.fbox:focus-visible { outline: 2px solid var(--wp-text); outline-offset: -2px; }
	.ftag { display: inline-block; max-width: 100%; box-sizing: border-box; padding: 0 8px; border-radius: 999px; font: 600 11px/20px var(--font-body); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; background: rgb(255 255 255 / 0.08); color: var(--wp-text-2w); }
	.ftag.file { background: color-mix(in srgb, var(--cyan) 14%, transparent); color: var(--cyan-light); }
	@media (prefers-color-scheme: light) { .ftag:not(.file) { background: rgb(124 58 237 / 0.08); } }
	.ro { font: 400 13px/1 var(--font-body); font-variant-numeric: tabular-nums; color: var(--wp-text-2w); }
	.sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
	.eq-flt-f { display: flex; align-items: center; gap: 12px; min-height: 56px; box-sizing: border-box; padding: 8px 16px 8px 20px; border-top: 1px solid var(--wp-line); }
	.eq-flt-f .set-sub { font-size: 12px; }
</style>
