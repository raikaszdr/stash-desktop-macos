<!-- Bass and Treble: a shelf each, −6 to +6 dB on steps of 0.5, the fill growing from the middle. -->
<script lang="ts">
	import { TONE_MOST, STEP, dbWords, stepped } from './curve';
	import type { EqLive } from './live.svelte';

	let { live, id, size = 'small' }: { live: EqLive; id: string; size?: 'small' | 'large' } = $props();
	const tones = $derived(
		(
			[
				['bass', 'Bass', live.bass],
				['treble', 'Treble', live.treble]
			] as const
		).map(([which, name, v]) => {
			const p = ((v + TONE_MOST) / (2 * TONE_MOST)) * 100;
			return { which, name, v, p, words: `${dbWords(v)} dB` };
		})
	);
</script>

<div class="eqt {size}">
	{#each tones as t (t.which)}
		<div class="eqt-r">
			<label for="{id}-{t.which}">{t.name}</label>
			<div class="eqt-sl">
				<div class="eqt-tr"><div class="eqt-fi" style="left: {Math.min(t.p, 50)}%; width: {Math.abs(t.p - 50)}%"></div><div class="eqt-th" style="left: {t.p}%"></div></div>
				<input id="{id}-{t.which}" type="range" min={-TONE_MOST} max={TONE_MOST} step={STEP} value={t.v} aria-valuetext={t.words} oninput={(e) => live.setTone(t.which, stepped(Number(e.currentTarget.value), TONE_MOST))} />
			</div>
			<span class="eqt-v" class:zero={t.v === 0}>{t.words}</span>
		</div>
	{/each}
</div>

<style>
	.eqt { display: flex; flex-direction: column; gap: 4px; }
	.eqt-r { display: flex; align-items: center; gap: 8px; height: 32px; }
	.large .eqt-r { gap: 10px; }
	label { width: 48px; flex: none; font: 500 13px/1 var(--font-body); color: var(--wp-text); }
	.large label { width: 52px; font-size: 14px; }
	.eqt-sl { position: relative; flex: 1; height: 32px; }
	.eqt-tr { position: absolute; left: 8px; right: 8px; top: 14px; height: 4px; border-radius: 2px; background: var(--wp-line-2); }
	.eqt-tr::before { content: ''; position: absolute; left: 50%; top: -4px; width: 2px; height: 12px; margin-left: -1px; border-radius: 1px; background: color-mix(in srgb, var(--wp-text) 30%, transparent); }
	.eqt-fi { position: absolute; top: 0; height: 4px; border-radius: 2px; background: var(--acc); }
	.eqt-th { position: absolute; top: -5px; width: 14px; height: 14px; margin-left: -7px; border-radius: 7px; background: var(--wp-text); box-shadow: 0 1px 4px rgb(0 0 0 / 0.4); }
	input { position: absolute; inset: 0; width: 100%; height: 100%; margin: 0; opacity: 0; cursor: pointer; -webkit-appearance: none; appearance: none; background: none; }
	input::-webkit-slider-thumb { -webkit-appearance: none; width: 16px; height: 32px; }
	.eqt-sl:has(input:focus-visible) .eqt-th { box-shadow: 0 0 0 4px color-mix(in srgb, var(--acc-text) 55%, transparent); }
	.eqt-v { width: 52px; flex: none; text-align: right; font: 500 13px/1 var(--font-display); font-variant-numeric: tabular-nums; color: var(--wp-text); }
	.large .eqt-v { width: 56px; }
	.eqt-v.zero { color: var(--wp-text-2); }
</style>
