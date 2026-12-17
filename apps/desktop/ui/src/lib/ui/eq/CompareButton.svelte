<!-- Hold to compare: held (pointer, Space or Enter), the song is heard without the equalizer at the same loudness; let go, with
     it again. Every way a hold can end lets go: pointer up or cancelled, its capture lost, the key up, the focus gone. -->
<script lang="ts">
	import type { EqLive } from './live.svelte';

	let { live }: { live: EqLive } = $props();
	const isKey = (e: KeyboardEvent) => e.key === ' ' || e.key === 'Enter';
</script>

<button
	type="button"
	class="btn ghost eqh"
	class:held={live.comparing}
	aria-pressed={live.comparing}
	disabled={!live.eq.on}
	onpointerdown={(e) => {
		if (e.button > 0) return;
		try {
			e.currentTarget.setPointerCapture(e.pointerId);
		} catch {
			/* a pointer that is gone already */
		}
		live.compareDown();
	}}
	onpointerup={() => live.compareUp()}
	onpointercancel={() => live.compareUp()}
	onlostpointercapture={() => live.compareUp()}
	onkeydown={(e) => {
		if (!isKey(e)) return;
		e.preventDefault();
		live.compareDown();
	}}
	onkeyup={(e) => {
		if (isKey(e)) live.compareUp();
	}}
	onblur={() => live.compareUp()}
	oncontextmenu={(e) => e.preventDefault()}
>
	<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><circle cx="12" cy="12" r="8" /><path d="M12 4a8 8 0 0 1 0 16z" fill="currentColor" /></svg>
	Hold to compare
</button>

<style>
	.eqh { flex: none; gap: 6px; touch-action: none; user-select: none; -webkit-user-select: none; }
	.eqh.held { border-color: var(--acc-text); background: color-mix(in srgb, var(--acc) 24%, transparent); }
	.eqh:disabled { opacity: 0.45; }
</style>
