// Deterministic fakes for the client's capabilities. See ../../SPEC.md,
// "The fake harness".

import {
  ClosedError,
  NetError,
  type Clock,
  type Net,
  type NetErrorKind,
  type Obligation,
  type Request,
  type Resolution,
  type ResolutionQuery,
  type ResolverHandle,
  type Response,
  type ScopeHandle,
  type WriteTicket,
} from "./client.ts";

function removeFrom<T>(items: T[], item: T): void {
  const index = items.indexOf(item);
  if (index >= 0) items.splice(index, 1);
}

// ---------------------------------------------------------------------------
// Network.

const encoder = new TextEncoder();

interface InFlight {
  readonly request: Request;
  readonly settle: (outcome: { response: Response } | { error: NetError }) => void;
}

export class FakeNet implements Net {
  readonly #inFlight: InFlight[] = [];
  readonly #seen: Request[] = [];
  #loseNextAcknowledgement = false;
  #resolution: Resolution | undefined;
  readonly #askers: ((resolution: Resolution) => void)[] = [];

  request(request: Request, signal: AbortSignal): Promise<Response> {
    if (signal.aborted) return Promise.reject(new NetError("cancelled"));
    this.#seen.push(request);
    if (this.#loseNextAcknowledgement && request.method !== "GET") {
      this.#loseNextAcknowledgement = false;
      return Promise.reject(new NetError("lost_acknowledgement"));
    }
    return new Promise((resolve, reject) => {
      const onAbort = () => {
        removeFrom(this.#inFlight, entry);
        reject(new NetError("cancelled"));
      };
      const entry: InFlight = {
        request,
        settle: (outcome) => {
          signal.removeEventListener("abort", onAbort);
          if ("response" in outcome) resolve(outcome.response);
          else reject(outcome.error);
        },
      };
      signal.addEventListener("abort", onAbort, { once: true });
      this.#inFlight.push(entry);
    });
  }

  resolve(
    _ticket: WriteTicket,
    _query: ResolutionQuery,
    signal?: AbortSignal,
  ): Promise<Resolution> {
    if (signal?.aborted) return Promise.reject(new NetError("cancelled"));
    if (this.#resolution !== undefined) return Promise.resolve(this.#resolution);
    return new Promise((resolve, reject) => {
      const onAbort = () => {
        removeFrom(this.#askers, answer);
        reject(new NetError("cancelled"));
      };
      const answer = (resolution: Resolution) => {
        signal?.removeEventListener("abort", onAbort);
        resolve(resolution);
      };
      signal?.addEventListener("abort", onAbort, { once: true });
      this.#askers.push(answer);
    });
  }

  /** Answers the oldest pending request. */
  respond(status: number, body: string | Uint8Array): void {
    const bytes = typeof body === "string" ? encoder.encode(body) : body;
    this.#takeOldest().settle({ response: { status, body: bytes } });
  }

  /** Fails the oldest pending request. */
  fail(kind: NetErrorKind): void {
    this.#takeOldest().settle({ error: new NetError(kind) });
  }

  /** Makes the next write's acknowledgement lost: recorded, but its outcome is unknown. */
  loseAcknowledgement(): void {
    this.#loseNextAcknowledgement = true;
  }

  /** Sets what later resolution questions report, answering any already waiting. */
  resolveAs(resolution: Resolution): void {
    this.#resolution = resolution;
    for (const answer of this.#askers.splice(0)) answer(resolution);
  }

  pending(): number {
    return this.#inFlight.length;
  }

  requests(): readonly Request[] {
    return this.#seen;
  }

  #takeOldest(): InFlight {
    const entry = this.#inFlight.shift();
    if (entry === undefined) throw new Error("no pending request");
    return entry;
  }
}

export function fakeNet(): FakeNet {
  return new FakeNet();
}

// ---------------------------------------------------------------------------
// Console.

export class FakeConsole {
  readonly #lines: string[] = [];

  print(text: string): void {
    this.#lines.push(text);
  }

  output(): readonly string[] {
    return this.#lines;
  }
}

export function fakeConsole(): FakeConsole {
  return new FakeConsole();
}

// ---------------------------------------------------------------------------
// Scheduler.

const MAX_TURNS = 10_000;

export class Scheduler implements Clock {
  readonly #parked: (() => void)[] = [];

  nextTurn(): Promise<void> {
    return new Promise((wake) => this.#parked.push(wake));
  }

  /** Lets every runnable task make progress until all are waiting. */
  async yield(): Promise<void> {
    for (let turn = 0; turn < MAX_TURNS; turn++) {
      // A macrotask boundary: every pending promise reaction runs first.
      await new Promise<void>((resume) => setImmediate(resume));
      if (this.#parked.length === 0) return;
      for (const wake of this.#parked.splice(0)) wake();
    }
    throw new Error(`scheduler did not settle within ${MAX_TURNS} turns`);
  }
}

export const scheduler = new Scheduler();

// ---------------------------------------------------------------------------
// Scope.

export class Scope {
  readonly #controller = new AbortController();
  readonly #tasks = new Set<Promise<unknown>>();
  readonly #cleanups: (() => void)[] = [];
  readonly #obligations = new Set<Obligation>();
  #open = true;

  handle(): ScopeHandle {
    return {
      signal: this.#controller.signal,
      isOpen: () => this.#open,
      spawn: (task) => this.#spawn(task),
      onClose: (cleanup) => {
        this.#cleanups.push(cleanup);
      },
      own: (obligation) => {
        this.#obligations.add(obligation);
      },
    };
  }

  /**
   * Cancels the scope's tasks, runs cleanup, and waits for the tasks to
   * finish. Throws `E_RESOURCE_UNCLOSED` if an owned obligation is undischarged.
   */
  async close(): Promise<void> {
    if (!this.#open) return;
    this.#open = false;
    this.#controller.abort();
    for (const cleanup of this.#cleanups.splice(0)) cleanup();
    await Promise.allSettled(this.#tasks);
    for (const obligation of this.#obligations) {
      if (!obligation.discharged) throw new Error("E_RESOURCE_UNCLOSED");
    }
  }

  #spawn<T>(task: (signal: AbortSignal) => Promise<T>): Promise<T> {
    if (!this.#open) throw new ClosedError();
    // Tasks start on a later turn, not inside the caller, like a real spawn.
    const signal = this.#controller.signal;
    const running = Promise.resolve().then(() => task(signal));
    this.#tasks.add(running);
    const forget = () => this.#tasks.delete(running);
    running.then(forget, forget);
    return running;
  }
}

// ---------------------------------------------------------------------------
// Resolver: an externally owned home for unknown writes.

export class Resolver {
  readonly #net: Net;
  readonly #tickets: WriteTicket[] = [];
  #open = true;

  constructor(net: Net) {
    this.#net = net;
  }

  handle(): ResolverHandle {
    return {
      isOpen: () => this.#open,
      adopt: (ticket) => {
        if (!this.#open) return false;
        this.#tickets.push(ticket);
        return true;
      },
    };
  }

  pending(): number {
    return this.#tickets.length;
  }

  /** Asks the network about every adopted ticket; returns the resolutions in order. */
  async drain(): Promise<Resolution[]> {
    const tickets = [...this.#tickets];
    const resolutions = await Promise.all(
      tickets.map((ticket) => this.#net.resolve(ticket, "ask")),
    );
    this.#tickets.splice(0, tickets.length);
    return resolutions;
  }

  close(): void {
    this.#open = false;
  }
}
