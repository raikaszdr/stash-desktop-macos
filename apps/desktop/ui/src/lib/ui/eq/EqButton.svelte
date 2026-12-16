<!-- The player bar's Equalizer (design B, the mockup's Desktop popover): the curve with its ten handles, the looks, Bass and
     Treble, hold to compare, the headphone correction, Reset and Save as look, and the way to the rest in Settings › Sound.
     The output in use keeps its own. Escape closes it and gives the focus back to the button. -->
<script lang="ts">
	import { goto } from '$app/navigation';
	import { untrack } from 'svelte';
	import Icon from '../Icon.svelte';
	import { outName } from '../equalizer';
	import { S, ui } from '../state.svelte';
	import CompareButton from './CompareButton.svelte';
	import EqCorrection from './EqCorrection.svelte';
	import EqCurve from './EqCurve.svelte';
	import EqLooks from './EqLooks.svelte';
	import EqTones from './EqTones.svelte';
	import SaveLook from './SaveLook.svelte';
	import { truthOf } from './curve';
	import { EqLive } from './live.svelte';

	let { class: cls = 'bar-ib' }: { class?: string } = $props();
	let open = $state(false);
	let btn = $state<HTMLButtonElement>();
	let panel = $state<HTMLElement>();
	let pos = $state({ x: 0, y: 0 });
	let naming = $state(false);

	const live = new EqLive();
	$effect(() => {
		const eq = S.v.eq;
		untrack(() => live.settle(eq));
	});
	$effect(() => () => live.destroy());

	const eq = $derived(S.v.eq);
	const truth = $derived(truthOf({ on: live.on, softer_db: eq.softer_db }, live.comparing));
	const fileFilters = $derived(eq.filters.filter((f) => f.from === 'file'));
	const forWhom = $derived(eq.output.name === 'auto' ? 'For the system’s choice. Each output keeps its own.' : `For ${outName(eq.output)}. Each output keeps its own.`);

	/** The panel lives beside the menus, in the window's frame: the player bar clips what is inside it. */
	function above(node: HTMLElement) {
		(btn?.closest('.wp-frame') ?? document.body).appendChild(node);
		return { destroy: () => node.remove() };
	}
	function place() {
		if (!btn || !panel) return;
		const b = btn.getBoundingClientRect();
		const p = panel.getBoundingClientRect();
		const x = Math.max(8, Math.min(b.right - p.width, window.innerWidth - p.width - 8));
		const y = b.top - p.height - 8;
		pos = { x, y: Math.max(8, Math.min(y, window.innerHeight - p.height - 8)) };
	}
	function toggle(e: MouseEvent) {
		e.stopPropagation();
		open = !open;
		naming = false;
	}
	function close(back = false) {
		live.compareUp();
		open = false;
		naming = false;
		if (back) btn?.focus();
	}
	$effect(() => {
		if (!open || !panel) return;
		place();
		panel.querySelector<HTMLElement>('[role="switch"]')?.focus();
		const outside = (e: PointerEvent) => {
			const t = e.target as Element;
			// The looks' menu (rename, delete) opens over the panel and is part of it.
			if (panel?.contains(t) || btn?.contains(t) || t.closest?.('.menu')) return;
			close();
		};
		const keys = (e: KeyboardEvent) => {
			if (e.key !== 'Escape' || ui.choices) return;
			e.stopPropagation();
			if (naming) naming = false;
			else close(true);
		};
		const again = () => place();
		document.addEventListener('pointerdown', outside, true);
		document.addEventListener('keydown', keys, true);
		window.addEventListener('resize', again);
		return () => {
			document.removeEventListener('pointerdown', outside, true);
			document.removeEventListener('keydown', keys, true);
			window.removeEventListener('resize', again);
		};
	});
	function settings(e: MouseEvent) {
		e.preventDefault();
		close();
		void goto('/settings?c=sound');
	}
</script>

<button type="button" bind:this={btn} class="{cls} eqb" class:on={eq.on} class:open aria-label={eq.on ? `Equalizer: ${eq.describe ?? 'on'}` : 'Equalizer'} title={eq.on && eq.describe ? `Equalizer · ${eq.describe}` : 'Equalizer'} aria-haspopup="dialog" aria-expanded={open} onclick={toggle}>
	<Icon name="equalizer" />
</button>

{#if open}
	<div class="eqp" use:above role="dialog" aria-labelledby="eqp-h" bind:this={panel} style="left: {pos.x}px; top: {pos.y}px">
		<div class="eqp-top">
			<div class="eqp-tt">
				<h2 id="eqp-h">Equalizer</h2>
				<p><Icon name="headphones" />{forWhom}</p>
			</div>
			<button type="button" role="switch" class="sw" aria-checked={eq.on} aria-labelledby="eqp-h" onclick={() => live.setOn(!eq.on)}><i></i></button>
		</div>
		<EqLooks {live} />
		<EqCurve size="small" bands={live.bands} bass={live.bass} treble={live.treble} on={live.on} comparing={live.comparing} file={fileFilters} onband={(i, db) => live.setBand(i, db)} ondrag={(d) => live.dragging(d)} />
		<div class="eqp-truth">
			<div class="eqp-tx">
				<p role="status">{truth ?? ''}</p>
				{#if live.on && !live.comparing}<p class="eqp-note"><Icon name="info" />Not bit-perfect while the equalizer is on</p>{/if}
				{#if eq.trouble}<p class="eqp-no" role="alert">{eq.trouble}</p>{/if}
			</div>
			<CompareButton {live} />
		</div>
		<div class="eqp-two">
			<EqTones {live} id="eqp-tone" />
			<EqCorrection {live} />
		</div>
		<div class="eqp-foot">
			<a href="/settings?c=sound" onclick={settings}>More in Settings › Sound</a>
			{#if !naming}<button type="button" class="btn ghost" onclick={() => live.reset()}>Reset</button>{/if}
			<SaveLook {live} bind:naming />
		</div>
	</div>
{/if}

<style>
	.eqb.on { color: var(--acc-text); }
	.eqb.open { background: var(--wp-hover); }
	.eqp { position: fixed; z-index: 60; width: 580px; max-width: calc(100vw - 16px); box-sizing: border-box; padding: 16px; border-radius: 16px; background: var(--wp-field); border: 1px solid var(--wp-line-2); box-shadow: var(--shadow-card); color: var(--wp-text); display: flex; flex-direction: column; gap: 14px; text-align: left; cursor: default; }
	.eqp-top { display: flex; align-items: flex-start; gap: 16px; }
	.eqp-tt { flex: 1; min-width: 0; }
	h2 { margin: 0; font: 600 15px/20px var(--font-body); color: var(--wp-text); }
	.eqp-tt p { margin: 2px 0 0; display: flex; align-items: center; gap: 6px; font: 400 13px/18px var(--font-body); color: var(--wp-text-2); }
	.eqp-tt p :global(.ic), .eqp-note :global(.ic) { width: 15px; height: 15px; flex: none; fill: currentColor; }
	.sw { position: relative; width: 44px; height: 26px; margin-top: 2px; border-radius: 13px; flex: none; background: var(--wp-line-2); transition: background-color var(--dur-short); }
	.sw i { position: absolute; left: 3px; top: 3px; width: 20px; height: 20px; border-radius: 50%; background: var(--cream); box-shadow: 0 1px 3px rgb(0 0 0 / 0.4); transition: transform var(--dur-short); }
	.sw[aria-checked='true'] { background: var(--acc); }
	.sw[aria-checked='true'] i { transform: translateX(18px); }
	.eqp-truth { display: flex; align-items: center; gap: 16px; min-height: 36px; }
	.eqp-tx { flex: 1; min-width: 0; }
	.eqp-tx p { margin: 0; font: 400 13px/18px var(--font-body); color: var(--wp-text); }
	.eqp-tx .eqp-note { margin-top: 2px; display: flex; align-items: center; gap: 5px; font-size: 12px; line-height: 16px; color: var(--wp-text-2); }
	.eqp-tx .eqp-no { margin-top: 2px; font-size: 12px; line-height: 16px; color: var(--red); }
	.eqp-two { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 16px; align-items: center; }
	.eqp-foot { display: flex; align-items: center; gap: 8px; padding-top: 14px; border-top: 1px solid var(--wp-line-2); }
	.eqp-foot a { margin-right: auto; display: inline-flex; align-items: center; min-height: 36px; font: 600 13px/1 var(--font-body); color: var(--acc-text); text-decoration: none; }
	@media (hover: hover) and (pointer: fine) { .eqp-foot a:hover { text-decoration: underline; } }
	@media (prefers-reduced-motion: reduce) { .sw, .sw i { transition: none; } }
</style>
