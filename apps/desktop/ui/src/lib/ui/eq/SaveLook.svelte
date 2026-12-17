<!-- "Save as look": the bands under a name the listener types (1 to 24 characters; up to 12 looks of their own). Shown as
     "Saved as {name}" while the bands are one of theirs. -->
<script lang="ts">
	import { player } from '../../app';
	import { trouble } from '../../desktop/folders.svelte';
	import type { EqLive } from './live.svelte';

	let { live, naming = $bindable(false) }: { live: EqLive; naming?: boolean } = $props();
	let name = $state('');
	let refused = $state<string | null>(null);
	let saving = $state(false);
	const mine = $derived(live.eq.looks.find((l) => l.own && l.id === live.eq.look) ?? null);

	function start() {
		name = '';
		refused = null;
		naming = true;
	}
	async function save(e: SubmitEvent) {
		e.preventDefault();
		const text = name.trim();
		if (!text || saving) return;
		saving = true;
		try {
			await player.saveEqLook(text);
			naming = false;
		} catch (x) {
			refused = trouble(x);
		} finally {
			saving = false;
		}
	}
	const focusNow = (node: HTMLInputElement) => node.focus();
</script>

{#if naming}
	<form class="eqs" onsubmit={save}>
		<input class="dev-input" aria-label="A name for this look" placeholder="Name this look" maxlength="24" bind:value={name} use:focusNow aria-describedby={refused ? 'eqs-no' : undefined} onkeydown={(e) => e.key === 'Escape' && (naming = false)} />
		<button type="submit" class="btn" disabled={!name.trim() || saving}>Save</button>
		<button type="button" class="btn ghost" onclick={() => (naming = false)}>Cancel</button>
		{#if refused}<p class="eqs-no" id="eqs-no" role="alert">{refused}</p>{/if}
	</form>
{:else}
	<button type="button" class="btn eqs-b" class:saved={!!mine} disabled={!!mine} onclick={start}>{mine ? `Saved as ${mine.name}` : 'Save as look'}</button>
{/if}

<style>
	.eqs { position: relative; display: flex; align-items: center; gap: 8px; }
	.eqs input { width: 170px; height: 36px; }
	.eqs .btn:disabled { opacity: 0.45; }
	.eqs-no { position: absolute; right: 0; top: calc(100% + 4px); margin: 0; font: 400 12px/1.3 var(--font-body); color: var(--red); white-space: nowrap; }
	.eqs-b { flex: none; }
	.eqs-b.saved { background: color-mix(in srgb, var(--acc) 40%, transparent); color: var(--wp-text); opacity: 1; }
</style>
