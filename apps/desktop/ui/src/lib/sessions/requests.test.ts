import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { BoothRequests, refusedText, type Request } from './requests';
import { RoomSocket, type Frame, type SocketLike } from './room';

class FakeSocket implements SocketLike {
	sent: Frame[] = [];
	onopen: SocketLike['onopen'] = null;
	onmessage: SocketLike['onmessage'] = null;
	onclose: SocketLike['onclose'] = null;
	onerror: SocketLike['onerror'] = null;
	constructor(readonly url: string) {}
	send(d: string) {
		this.sent.push(JSON.parse(d));
	}
	close() {}
	open() {
		this.onopen?.({});
	}
	recv(m: object) {
		this.onmessage?.({ data: JSON.stringify(m) });
	}
	drop(code = 1006) {
		this.onclose?.({ code });
	}
}

const req = (id: string, t: string): Request => ({ id, from: `L-${id}`, track: { t, a: 'Artist' } as Request['track'] });
const A = req('r1', 'Redbone');
const B = req('r2', 'Ivy');
const C = req('r3', 'Lost');
const FULL = { t: 'refused', what: 'request', reason: 'queue_full' };

let sockets: FakeSocket[];
let told: string[];
let desk: BoothRequests;

/** The host's room over a fake socket, wired to the booth as session.svelte.ts wires it: a new socket, the list, a refusal and its line. */
function host() {
	const room: RoomSocket = new RoomSocket(
		'https://stashfm.app/v1/rooms',
		'ABCDEFGH',
		{ hostKey: 'h'.repeat(43) },
		(f) => {
			if (f.t === 'welcome') desk.reset();
			else if (f.t === 'requests') desk.take(f.requests);
			else if (f.t === 'refused') {
				const r = desk.refused(f);
				const said = r && refusedText(f, r);
				if (said) told.push(said);
			}
		},
		() => {},
		{
			open: (url) => {
				const s = new FakeSocket(url);
				sockets.push(s);
				return s;
			}
		}
	);
	desk = new BoothRequests((m) => room.send(m));
	room.connect();
	sockets[0]!.open();
	sockets[0]!.recv({ t: 'welcome', memberId: 'HOST2345', token: 'tok-1', state: {} });
}
const socket = () => sockets.at(-1)!;
const actions = () => socket().sent.filter((f) => f.t === 'requestAction');
const ids = () => desk.list.map((r) => r.id);

beforeEach(() => {
	vi.useFakeTimers();
	sockets = [];
	told = [];
});
afterEach(() => vi.useRealTimers());

describe('the booth’s requests', () => {
	it('Next sends the answer and the request leaves the booth; the room’s next list settles it', () => {
		host();
		socket().recv({ t: 'requests', requests: [A, B] });
		expect(desk.answer('r1', 'next')).toBe(true);
		expect(actions()).toEqual([{ t: 'requestAction', id: 'r1', action: 'next' }]);
		expect(ids()).toEqual(['r2']);
		socket().recv({ t: 'queue', queue: [{ t: 'Redbone', a: 'Artist', by: 'L-r1' }] });
		socket().recv({ t: 'requests', requests: [B] });
		expect(ids()).toEqual(['r2']);
		socket().recv(FULL); // nothing answered here is open now
		expect(ids()).toEqual(['r2']);
		expect(told).toEqual([]);
	});

	it('a full queue: the request the room refused comes back where it was, and the host is told why', () => {
		host();
		socket().recv({ t: 'requests', requests: [A, B, C] });
		desk.answer('r2', 'queue');
		expect(ids()).toEqual(['r1', 'r3']);
		socket().recv(FULL);
		expect(ids()).toEqual(['r1', 'r2', 'r3']);
		expect(told).toEqual(['The queue is full, so Ivy is still waiting. Try again in a bit.']);
		// It can be answered again.
		expect(desk.answer('r2', 'next')).toBe(true);
		expect(actions().at(-1)).toEqual({ t: 'requestAction', id: 'r2', action: 'next' });
	});

	it('stays out of the booth while its answer is on its way, even when a list comes first', () => {
		host();
		socket().recv({ t: 'requests', requests: [A, B] });
		desk.answer('r1', 'next');
		// Someone asked for a song before the room got to the answer: that list still has r1.
		socket().recv({ t: 'requests', requests: [A, B, C] });
		expect(ids()).toEqual(['r2', 'r3']);
		socket().recv(FULL);
		expect(ids()).toEqual(['r1', 'r2', 'r3']);
		expect(told).toHaveLength(1);
	});

	it('the room answers in order: a refusal is about the oldest Next or Queue still open, never a Pass', () => {
		host();
		socket().recv({ t: 'requests', requests: [A, B, C] });
		desk.answer('r1', 'pass');
		desk.answer('r2', 'next');
		desk.answer('r3', 'queue');
		expect(ids()).toEqual([]);
		// The pass and r2 went through; r3 didn't fit.
		socket().recv({ t: 'requests', requests: [C] });
		expect(ids()).toEqual([]);
		socket().recv(FULL);
		expect(ids()).toEqual(['r3']);
		expect(told).toEqual(['The queue is full, so Lost is still waiting. Try again in a bit.']);
	});

	it('the first answer refused and the second in: each settles on its own', () => {
		host();
		socket().recv({ t: 'requests', requests: [A, B] });
		desk.answer('r1', 'next');
		desk.answer('r2', 'queue');
		socket().recv(FULL);
		expect(ids()).toEqual(['r1']);
		socket().recv({ t: 'requests', requests: [A] });
		expect(ids()).toEqual(['r1']);
		expect(told).toEqual(['The queue is full, so Redbone is still waiting. Try again in a bit.']);
	});

	it('nothing is sent or taken out while the room is reconnecting; a new socket forgets the answers sent on the old one', () => {
		host();
		socket().recv({ t: 'requests', requests: [A, B] });
		desk.answer('r1', 'next');
		socket().drop(); // the room never answered on that socket
		expect(desk.answer('r2', 'queue')).toBe(false); // back in a moment: nothing can be sent
		expect(actions()).toHaveLength(1);
		expect(ids()).toEqual(['r2']);
		vi.advanceTimersByTime(1_000);
		expect(sockets).toHaveLength(2);
		socket().open();
		socket().recv({ t: 'welcome', memberId: 'HOST2345', token: 'tok-2', state: {} });
		socket().recv({ t: 'requests', requests: [A, B] });
		expect(ids()).toEqual(['r1', 'r2']);
		socket().recv(FULL);
		expect(ids()).toEqual(['r1', 'r2']);
		expect(told).toEqual([]);
	});

	it('only a request the room refused is put back: other refusals, and requests not in the booth, do nothing', () => {
		host();
		socket().recv({ t: 'requests', requests: [A] });
		expect(desk.answer('r9', 'next')).toBe(false);
		expect(actions()).toEqual([]);
		desk.answer('r1', 'queue');
		socket().recv({ t: 'refused', what: 'skip', reason: 'host_reconnecting' });
		expect(ids()).toEqual([]);
		// A request refusal this player has no words for still puts it back, without a line.
		socket().recv({ t: 'refused', what: 'request', reason: 'something_new' });
		expect(ids()).toEqual(['r1']);
		expect(told).toEqual([]);
	});

	it('checks the room’s list as the booth did before', () => {
		host();
		socket().recv({ t: 'requests', requests: [A, null, { id: 'x' }, { id: 'y', from: 'L', track: { a: 'no title' } }, B] });
		expect(ids()).toEqual(['r1', 'r2']);
		socket().recv({ t: 'requests', requests: 'nonsense' });
		expect(ids()).toEqual([]);
	});
});
