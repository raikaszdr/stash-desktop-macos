import { describe, expect, it } from 'vitest';
import { byOrigin, filterOf, hearted, likedChips, shownFilter } from './liked-origins';

/** A like as the Liked page holds it: `likedOn` absent when where it was made is unknown. */
type Like = { title: string; likedOn?: string[] };
const stash: Like = { title: 'Stash', likedOn: ['stash'] };
const unknown: Like = { title: 'Unknown' };
const spotify: Like = { title: 'Spotify', likedOn: ['spotify'] };
const both: Like = { title: 'Both', likedOn: ['stash', 'youtube'] };
const nowhere: Like = { title: 'Nowhere', likedOn: [] };

describe('where a like was made', () => {
	it('hearts the Stash like alone, an unknown one counting as made in Stash', () => {
		expect([stash, unknown, spotify, both, nowhere].map(hearted)).toEqual([true, true, false, true, false]);
	});

	it('shows a chip for each place with likes, and no row when fewer than two have', () => {
		expect(likedChips([stash, unknown])).toEqual([]);
		expect(likedChips([spotify])).toEqual([]);
		expect(likedChips([nowhere, stash])).toEqual([]);
		expect(likedChips([unknown, spotify])).toEqual(['all', 'stash', 'spotify']);
		expect(likedChips([spotify, both, nowhere])).toEqual(['all', 'stash', 'spotify', 'youtube']);
	});

	it('sifts by the chip: All keeps every like, one made nowhere known too', () => {
		const likes = [stash, unknown, spotify, both, nowhere];
		expect(byOrigin(likes, 'all').map((l) => l.title)).toEqual(['Stash', 'Unknown', 'Spotify', 'Both', 'Nowhere']);
		expect(byOrigin(likes, 'stash').map((l) => l.title)).toEqual(['Stash', 'Unknown', 'Both']);
		expect(byOrigin(likes, 'youtube').map((l) => l.title)).toEqual(['Both']);
		expect(byOrigin(likes, 'soundcloud')).toEqual([]);
	});

	it('keeps a remembered chip only while it is shown', () => {
		expect(shownFilter('youtube', ['all', 'stash', 'youtube'])).toBe('youtube');
		expect(shownFilter('youtube', ['all', 'stash', 'spotify'])).toBe('all');
		expect(shownFilter('stash', [])).toBe('all');
		expect([filterOf('spotify'), filterOf('all'), filterOf('tidal'), filterOf(null)]).toEqual(['spotify', 'all', 'all', 'all']);
	});
});
