<!-- The headphone correction, beside Bass and Treble: a file made for the listener's headphones (autoeq.app, in Equalizer APO's
     format), its curve the cyan line on the plot. Chosen with the system's own dialog; removed in Settings. -->
<script lang="ts">
	import { player } from '../../app';
	import { trouble } from '../../desktop/folders.svelte';
	import Icon from '../Icon.svelte';
	import { ui } from '../state.svelte';
	import type { EqLive } from './live.svelte';

	let { live, size = 'small', removable = false }: { live: EqLive; size?: 'small' | 'large'; removable?: boolean } = $props();
	let picking = $state(false);
	let refused = $state<string | null>(null);
	let gone = false;
	$effect(() => () => (gone = true));
	const c = $derived(live.eq.correction);

	async function choose() {
		if (picking) return;
		picking = true;
		refused = null;
		try {
			await player.eqFromFile();
		} catch (e) {
			// Said here; said where the listener is when this view went while the dialog was open.
			if (gone) ui.toast(trouble(e));
			else refused = trouble(e);
		} finally {
			picking = false;
		}
	}
</script>

<div class="eqk {size}">
	<span class="eqk-i"><Icon name="headphones" /></span>
	<span class="eqk-t">
		<span class="eqk-n" title={c?.summary}>{c ? c.name : 'Headphone correction'}</span>
		<span class="eqk-s"><span class="eqk-dash" class:on={!!c && live.eq.on}></span>{c ? `Tuned for this pair · ${c.filters} ${c.filters === 1 ? 'filter' : 'filters'}` : 'From autoeq.app, in Equalizer APO format'}</span>
		{#if refused}<span class="eqk-no" role="alert">{refused}</span>{/if}
	</span>
	<button type="button" class="eqk-a" disabled={picking} onclick={choose}>{c ? 'Change…' : 'Choose file…'}</button>
	{#if c && removable}<button type="button" class="eqk-a" onclick={() => player.setEq({ correction: null })}>Remove</button>{/if}
</div>

<style>
	.eqk { display: flex; align-items: center; gap: 10px; min-height: 72px; box-sizing: border-box; padding: 8px 10px 8px 12px; border-radius: 12px; background: rgb(255 255 255 / 0.04); border: 1px solid var(--wp-line); min-width: 0; }
	@media (prefers-color-scheme: light) { .eqk { background: rgb(124 58 237 / 0.04); } }
	.eqk-i { display: grid; place-items: center; width: 32px; height: 32px; flex: none; border-radius: 16px; background: color-mix(in srgb, var(--cyan) 14%, transparent); color: var(--cyan-light); }
	.large .eqk-i { width: 36px; height: 36px; border-radius: 18px; }
	.eqk-i :global(.ic) { width: 18px; height: 18px; }
	.eqk-t { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px; }
	.eqk-n { font: 500 14px/18px var(--font-body); color: var(--wp-text); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
	.eqk-s { display: flex; align-items: center; gap: 6px; font: 400 12px/16px var(--font-body); color: var(--wp-text-2); }
	.eqk-dash { width: 12px; height: 2px; flex: none; border-radius: 1px; background: var(--wp-line-2); }
	.eqk-dash.on { background: var(--cyan-light); }
	.eqk-no { font: 400 12px/16px var(--font-body); color: var(--red); }
	.eqk-a { flex: none; display: inline-flex; align-items: center; min-height: 36px; padding: 0 4px; border-radius: 8px; font: 600 13px/1 var(--font-body); color: var(--acc-text); }
	.eqk-a:disabled { opacity: 0.5; }
	@media (hover: hover) and (pointer: fine) { .eqk-a:hover { text-decoration: underline; } }
</style>
