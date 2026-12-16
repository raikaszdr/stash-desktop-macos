<!-- The headphone correction, a full-width row under Bass and Treble: a file made for the listener's headphones (autoeq.app,
     in Equalizer APO's format), its curve the cyan line on the plot. The icon, the name and one line under it, and the action
     at the right: chosen with the system's own dialog, changed, and (in Settings) removed. -->
<script lang="ts">
	import { player } from '../../app';
	import { trouble } from '../../desktop/folders.svelte';
	import Icon from '../Icon.svelte';
	import { ui } from '../state.svelte';
	import type { EqLive } from './live.svelte';

	let { live, removable = false }: { live: EqLive; removable?: boolean } = $props();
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

<div class="eqk">
	<span class="eqk-i"><Icon name="headphones" /></span>
	<span class="eqk-t">
		<span class="eqk-n" title={c?.summary}>{c ? c.name : 'Headphone correction'}</span>
		<span class="eqk-s">{c ? `Tuned for this pair · ${c.filters} ${c.filters === 1 ? 'filter' : 'filters'}` : 'None · an Equalizer APO file, e.g. from autoeq.app'}</span>
		{#if refused}<span class="eqk-no" role="alert">{refused}</span>{/if}
	</span>
	<span class="eqk-acts">
		<button type="button" class="eqk-a" disabled={picking} onclick={choose}>{c ? 'Change…' : 'Choose file…'}</button>
		{#if c && removable}<button type="button" class="eqk-a" onclick={() => player.setEq({ correction: null })}>Remove</button>{/if}
	</span>
</div>

<style>
	.eqk { display: flex; align-items: center; gap: 10px; min-height: 44px; box-sizing: border-box; padding: 6px 8px 6px 10px; border-radius: 12px; background: rgb(255 255 255 / 0.04); border: 1px solid var(--wp-line); min-width: 0; }
	@media (prefers-color-scheme: light) { .eqk { background: rgb(124 58 237 / 0.04); } }
	.eqk-i { display: grid; place-items: center; width: 32px; height: 32px; flex: none; border-radius: 16px; background: color-mix(in srgb, var(--cyan) 14%, transparent); color: var(--cyan-light); }
	.eqk-i :global(.ic) { width: 18px; height: 18px; }
	.eqk-t { flex: 1 1 auto; min-width: 0; display: flex; flex-direction: column; gap: 1px; }
	.eqk-n, .eqk-s { min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
	.eqk-n { font: 500 14px/18px var(--font-body); color: var(--wp-text); }
	.eqk-s { font: 400 12px/16px var(--font-body); color: var(--wp-text-2); }
	.eqk-no { font: 400 12px/16px var(--font-body); color: var(--red); }
	.eqk-acts { display: flex; align-items: center; gap: 4px; flex: none; }
	.eqk-a { display: inline-flex; align-items: center; min-height: 36px; padding: 0 6px; border-radius: 8px; font: 600 13px/1 var(--font-body); color: var(--acc-text); white-space: nowrap; }
	.eqk-a:disabled { opacity: 0.5; }
	@media (hover: hover) and (pointer: fine) { .eqk-a:hover { text-decoration: underline; } }
</style>
