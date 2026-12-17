<!-- The looks as chips: Stash's own, then the listener's (right-click or the menu key on one of theirs: rename, delete). The
     look the bands are is on; once a band moves off it, none is, and the one chosen last says ", edited". -->
<script lang="ts">
	import { chipsOf } from './curve';
	import type { EqLive } from './live.svelte';

	let { live, class: cls = '' }: { live: EqLive; class?: string } = $props();
	const chips = $derived(chipsOf(live.eq));
</script>

<div class="eql {cls}" role="group" aria-label="Looks">
	{#each chips as c (c.id)}
		<button
			type="button"
			class="chip"
			class:on={c.on}
			class:edited={c.edited}
			aria-pressed={c.on}
			title={c.own ? `${c.name}: right-click to rename or delete` : undefined}
			onclick={() => live.pick(c.id)}
			oncontextmenu={(e) => live.lookMenu(e, c.id)}>{c.name}</button
		>
	{/each}
</div>

<style>
	.eql { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
	.chip.on { background: color-mix(in srgb, var(--acc) 24%, transparent); }
	.chip.edited { border-color: color-mix(in srgb, var(--acc-text) 75%, transparent); color: var(--wp-text); }
</style>
