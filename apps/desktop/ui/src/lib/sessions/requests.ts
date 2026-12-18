/**
 * The booth's requests (the host's side of a session): the ones waiting, as the room lists them (`requests`, oldest first), and
 * the host's answers to them (`requestAction`: Next, Queue or Pass). An answered request leaves the booth at once.
 *
 * Next and Queue can be turned down. When the room's queue is full, the room keeps the request waiting and answers only
 * `refused {what: "request", reason: "queue_full"}`, which names no request (the share Worker's room.js, `requestAction`). The
 * room answers in the order it was asked, so a refusal is about the oldest Next or Queue it hasn't settled yet: that request goes
 * back where it was, and the host is told why. An answer is settled once the room's list no longer has its request (it went in,
 * or its listener took it back), or by a refusal. A new socket (a reconnect) forgets the answers still open: the list the room
 * sends with its welcome is the truth.
 */
import type { WireTrack } from '../share/rules';
import type { Frame } from './room';

/** A request waiting for the DJ (the host sees everyone's). */
export type Request = { id: string; from: string; track: WireTrack };
export type Answer = 'next' | 'queue' | 'pass';

/** The most the booth lists (the room's own cap is 30 waiting). */
const MAX_LISTED = 30;

export class BoothRequests {
	/** The room's last list, oldest first. */
	private room: Request[] = [];
	/** Answers sent and not settled yet, oldest first. */
	private open: { id: string; action: Answer }[] = [];

	constructor(private readonly send: (m: Frame) => boolean) {}

	/** What the booth shows: the room's list, less the requests this host has just answered. */
	get list(): Request[] {
		return this.room.filter((r) => !this.open.some((a) => a.id === r.id));
	}

	/** The room's list (a `requests` frame), checked; returns it as the room has it. */
	take(v: unknown): Request[] {
		const list = (Array.isArray(v) ? v : []).filter((r): r is Request => !!r && typeof r.id === 'string' && typeof r.from === 'string' && !!r.track && typeof r.track.t === 'string').slice(0, MAX_LISTED);
		this.room = list;
		this.open = this.open.filter((a) => list.some((r) => r.id === a.id));
		return list;
	}

	/** Next, Queue or Pass on a request in the booth. False when it isn't there, or when it couldn't be sent (the room is reconnecting). */
	answer(id: string, action: Answer): boolean {
		if (!this.list.some((r) => r.id === id) || !this.send({ t: 'requestAction', id, action })) return false;
		this.open.push({ id, action });
		return true;
	}

	/** A `refused` frame: the request it turned down, back in the booth; null when it wasn't about a request answered here. */
	refused(f: Frame): Request | null {
		if (f.t !== 'refused' || f.what !== 'request') return null;
		const i = this.open.findIndex((a) => a.action !== 'pass'); // Pass always goes through
		if (i < 0) return null;
		const [a] = this.open.splice(i, 1);
		return this.room.find((r) => r.id === a!.id) ?? null;
	}

	/** A new socket: answers sent on the old one are forgotten. */
	reset(): void {
		this.open = [];
	}
}

/** What the host is told when the room turns down their Next or Queue (null: a refusal this player has no words for). */
export function refusedText(f: Frame, r: Request): string | null {
	return f.reason === 'queue_full' ? `The queue is full, so ${r.track.t} is still waiting. Try again in a bit.` : null;
}
