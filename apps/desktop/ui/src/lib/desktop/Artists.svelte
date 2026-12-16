<!-- Library › Artists: the library's artists as the web player's round artist cards, read from the core a page at a time as the grid
     is scrolled, in the order chosen (A to Z, most songs, most played, played last, added last; the choice is remembered). The
     core puts them in order, so no list is read whole for it. A card opens the artist's page. -->
<script lang="ts">
	import * as core from '../core';
	import Card from '../ui/Card.svelte';
	import { songs } from '../ui/format';
	import { fold } from '../identity';
	import { more } from './more';
	import { ARTIST_SORTS, ARTIST_SORT_KEPT, readArtistSort } from './artist-sort';

	/** What is typed in the library's search box: the grid shows only what matches it. */
	let { q = '', here = false }: { q?: string; here?: boolean } = $props();
	const needle = $derived(fold(q));

	const saved = typeof localStorage === 'undefined' ? null : localStorage.getItem(ARTIST_SORT_KEPT);
	let sort = $state<core.ArtistSort>(readArtistSort(saved));
	function choose(next: core.ArtistSort) {
		sort = next;
		try {
			localStorage.setItem(ARTIST_SORT_KEPT, next);
		} catch {
			/* a full or closed store: the choice lasts this run */
		}
	}

	const PAGE = 120;
	let rows = $state.raw<core.ArtistRow[]>([]);
	let done = $state(false);
	let failure = $state<string | null>(null);

	/** How many cards are drawn: a page more each time the end of the grid comes near, however many rows are read. */
	let upTo = $state(PAGE);

	// What is read is for one question (all artists, or only those with a file here, in one order): when it changes, the grid
	// starts again, and a page that answers the old question is dropped (the window learns the mode just after this opens).
	const question = () => `${here}|${sort}`;
	let asked: string | null = null;
	$effect(() => {
		const now = question();
		if (asked === null || now === asked) {
			asked = now;
			return;
		}
		asked = now;
		rows = [];
		done = false;
		failure = null;
		upTo = PAGE;
		void load();
	});

	/** The page being read, and for which question: a second ask meanwhile (the grid's end marker, as the grid starts again)
	 * waits for it rather than reading the same page twice. */
	let reading: { question: string; page: Promise<boolean> } | null = null;
	/** Reads the next page from the core. */
	function read(): Promise<boolean> {
		if (done) return Promise.resolve(false);
		const was = question();
		if (reading?.question === was) return reading.page;
		const page = (async () => {
			try {
				const page = await core.artistsAt(rows.length, PAGE, undefined, here, sort);
				if (was !== question()) return false;
				rows = [...rows, ...page];
				done = page.length < PAGE;
				failure = null;
				return !done;
			} catch (e) {
				if (was === question()) failure = core.said(e);
				return false;
			} finally {
				if (reading?.question === was) reading = null;
			}
		})();
		reading = { question: was, page };
		return page;
	}
	// Searching looks through everything, so the rest of the pages are read first (a few hundred rows a page).
	$effect(() => {
		if (!needle || done) return;
		let stop = false;
		(async () => {
			while (!stop && (await read())) {
				/* the next page */
			}
		})();
		return () => {
			stop = true;
		};
	});
	/** The end of the grid came near: a page more of what is already read, else the next page from the core. */
	async function load(): Promise<boolean> {
		if (upTo < matching.length) {
			upTo += PAGE;
			return true;
		}
		if (needle) return false;
		const again = await read();
		upTo = rows.length;
		return again;
	}
	// A new search starts from the top.
	$effect(() => {
		void needle;
		upTo = PAGE;
	});
	const matching = $derived(needle ? rows.filter((a) => fold(a.name).includes(needle)) : rows);
	const shown = $derived(matching.slice(0, upTo));
	const art = (a: core.ArtistRow) => {
		const url = core.artUrl(a.art);
		return url ? [{ url }] : undefined;
	};
	/** Two letters for an artist with no picture ("Vince Staples" -> "VS"). */
	const initials = (name: string) => name.replace(/[([{].*?[)\]}]/g, ' ').split(/\s+/).filter((w) => /\p{L}/u.test(w)).slice(0, 2).map((w) => w.match(/\p{L}/u)![0].toUpperCase()).join('');
	const sub = (a: core.ArtistRow) => [a.albums ? (a.albums === 1 ? '1 album' : `${a.albums} albums`) : '', songs(a.tracks)].filter(Boolean).join(' · ');
</script>

<div class="ag-bar" role="radiogroup" aria-label="Sort artists by">
	<span class="ag-lab">Sort by</span>
	{#each ARTIST_SORTS as s (s.id)}
		<button type="button" class="chip" class:on={sort === s.id} role="radio" aria-checked={sort === s.id} onclick={() => choose(s.id)}>{s.label}</button>
	{/each}
</div>

{#if shown.length}
	<div class="cards cards-artists">
		{#each shown as a (a.id)}
			<Card title={a.name} sub={sub(a)} artwork={art(a)} href="/artist/library/{a.id}" ini={initials(a.name)} />
		{/each}
	</div>
{:else if needle && rows.length}
	<p class="s-hint">{done ? `No artist in your library matches “${q.trim()}”.` : 'Looking…'}</p>
{:else if done}
	<p class="s-hint">No artists yet. Artists show up here once your library has songs.</p>
{/if}
{#if failure}
	<p class="s-hint" role="alert">{failure} <button type="button" class="lnk" onclick={() => void load()}>Try again</button></p>
{:else if !done || upTo < matching.length}
	{#key `${needle}|${sort}`}<div class="more" use:more={load} aria-hidden="true"></div>{/key}
{/if}

<style>
	/* the Albums list's bar (Albums.svelte), as it is there */
	.ag-bar { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin: 0 0 14px; }
	.ag-lab { color: var(--wp-text-2); font: 500 13px/1 var(--font-body); margin-right: 2px; }
	.more { height: 1px; }
	/* the web player's artist cards (its Artists shelf): centred, the picture a circle */
	.cards-artists :global(.card) { text-align: center; }
	.cards-artists :global(.card > .cv) { border-radius: 50%; }
</style>
