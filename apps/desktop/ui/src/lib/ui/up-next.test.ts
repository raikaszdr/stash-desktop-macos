import { describe, expect, it } from 'vitest';
import { canMoveDown, canMoveUp } from './up-next';

describe('Up next’s Move up and Move down', () => {
	it('offers Move up only to a song that stays after the one playing', () => {
		// Playing the song at place 4: Up next starts at 5.
		expect(canMoveUp(5, 4)).toBe(false); // the first of Up next would go before the playing song
		expect(canMoveUp(6, 4)).toBe(true);
		expect(canMoveUp(200, 4)).toBe(true);
		// Playing the first song.
		expect(canMoveUp(1, 0)).toBe(false);
		expect(canMoveUp(2, 0)).toBe(true);
	});

	it('with nothing playing, any song but the first moves up', () => {
		expect(canMoveUp(0, -1)).toBe(false);
		expect(canMoveUp(1, -1)).toBe(true);
		expect(canMoveUp(0)).toBe(false);
		expect(canMoveUp(1)).toBe(true);
	});

	it('offers Move down while a song follows', () => {
		expect(canMoveDown(5, 7)).toBe(true);
		expect(canMoveDown(6, 7)).toBe(false); // the last
		expect(canMoveDown(5, undefined)).toBe(false); // the queue's length unknown
	});
});
