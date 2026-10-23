// A live subscription client: watches on server queries, fenced delivery to
// listeners, and writes whose outcome may be unknown. See ../../SPEC.md.

// ---------------------------------------------------------------------------
// Capabilities the client is given. The harness provides fakes of each.

export type Method = "GET" | "POST";

export interface Request {
  readonly method: Method;
  readonly origin: string;
  readonly path: string;
  readonly body: string;
}

export interface Response {
  readonly status: number;
  readonly body: Uint8Array;
}

/**
 * Network failure kinds. `refused` certifies the request was not performed;
 * `cancelled` and `closed` end a watch; the rest leave the outcome unknown.
 */
export type NetErrorKind =
  | "refused"
  | "reset"
  | "lost_acknowledgement"
  | "cancelled"
  | "closed";

export class NetError extends Error {
  override readonly name = "NetError";
  constructor(readonly kind: NetErrorKind) {
    super(kind);
  }
}

export type Resolution = "committed" | "not_committed";
export type ResolutionQuery = "ask";

/** Identifies a write whose acknowledgement was lost. */
export interface WriteTicket {
  readonly origin: string;
  readonly key: string;
  readonly generation: number;
}

export interface Net {
  /** Submits a request. The request counts as submitted once this returns. */
  request(request: Request, signal: AbortSignal): Promise<Response>;
  /** Asks whether a write with a lost acknowledgement took effect. */
  resolve(
    ticket: WriteTicket,
    query: ResolutionQuery,
    signal?: AbortSignal,
  ): Promise<Resolution>;
}

export interface Clock {
  /** Parks the calling task until the scheduler's next turn. */
  nextTurn(): Promise<void>;
}

/** Something a scope must see released before it ends. */
export interface Obligation {
  readonly discharged: boolean;
}

export interface ScopeHandle {
  readonly signal: AbortSignal;
  isOpen(): boolean;
  /** Runs `task` inside the scope; throws `ClosedError` if the scope is closed. */
  spawn<T>(task: (signal: AbortSignal) => Promise<T>): Promise<T>;
  /** Registers cleanup to run when the scope closes. */
  onClose(cleanup: () => void): void;
  /** Ties an obligation to the scope; the scope reports it if undischarged at close. */
  own(obligation: Obligation): void;
}

export interface ResolverHandle {
  isOpen(): boolean;
  /** Takes over a ticket; returns false if the resolver is closed. */
  adopt(ticket: WriteTicket): boolean;
}

export class ClosedError extends Error {
  override readonly name = "Closed";
  constructor() {
    super("Closed");
  }
}

// ---------------------------------------------------------------------------
// Public types.

export type Row = string;
export type Listener = (rows: readonly Row[]) => void;

export interface Update {
  readonly seq: number;
  readonly rows: readonly Row[];
}

export interface Subscription {
  readonly query: string;
  readonly open: boolean;
}

export interface Receipt {
  readonly status: number;
  readonly body: string;
}

export type WriteOutcome =
  | { readonly kind: "committed"; readonly receipt: Receipt }
  | { readonly kind: "failed"; readonly error: NetErrorKind }
  | { readonly kind: "unknown"; readonly obligation: UnknownObligation }
  | { readonly kind: "cancelled" };

export interface PendingWrite {
  readonly key: string;
  readonly generation: number;
}

export interface Watch {
  readonly query: string;
  readonly generation: number;
  readonly lastSeq: number;
}

export interface Client {
  readonly origin: string;
  /** Open watches by query. */
  readonly watches: ReadonlyMap<string, Watch>;
  /** Writes in flight, oldest first. */
  readonly pendingWrites: readonly PendingWrite[];
}

// ---------------------------------------------------------------------------
// Internal state.

class WatchState implements Watch {
  generation = 0;
  lastSeq = -1;
  removed = false;
  readonly registrations: Registration[] = [];
  constructor(readonly query: string) {}
}

class Registration implements Subscription {
  open = true;
  constructor(
    readonly client: ClientState,
    readonly watch: WatchState,
    readonly listener: Listener,
  ) {}
  get query(): string {
    return this.watch.query;
  }
}

class ClientState implements Client {
  readonly watches = new Map<string, WatchState>();
  readonly pendingWrites: PendingWrite[] = [];
  writeGeneration = 0;
  constructor(
    readonly scope: ScopeHandle,
    readonly net: Net,
    readonly clock: Clock,
    readonly origin: string,
  ) {}
}

function removeFrom<T>(items: T[], item: T): void {
  const index = items.indexOf(item);
  if (index >= 0) items.splice(index, 1);
}

function state(client: Client): ClientState {
  if (!(client instanceof ClientState)) {
    throw new TypeError("not a client created by createClient");
  }
  return client;
}

// ---------------------------------------------------------------------------
// Lifecycle.

export function createClient(
  scope: ScopeHandle,
  net: Net,
  clock: Clock,
  origin: string,
): Client {
  const client = new ClientState(scope, net, clock, origin);
  scope.onClose(() => {
    for (const watch of [...client.watches.values()]) {
      for (const registration of [...watch.registrations]) {
        close(registration);
      }
    }
  });
  return client;
}

/** Registers `listener` on `query`, starting or joining its watch. */
export function observe(
  client: Client,
  query: string,
  listener: Listener,
): Subscription {
  const self = state(client);
  if (!self.scope.isOpen()) throw new ClosedError();
  const watch = self.watches.get(query) ?? startWatch(self, query);
  watch.generation += 1;
  const registration = new Registration(self, watch, listener);
  watch.registrations.push(registration);
  return registration;
}

function startWatch(client: ClientState, query: string): WatchState {
  const watch = new WatchState(query);
  client.watches.set(query, watch);
  void client.scope.spawn((signal) => runWatch(client, watch, signal));
  return watch;
}

/** Closes the registration; its listener is never called again. */
export function unsubscribe(subscription: Subscription): void {
  if (!(subscription instanceof Registration)) {
    throw new TypeError("not a subscription returned by observe");
  }
  close(subscription);
}

function close(registration: Registration): void {
  if (!registration.open) return;
  registration.open = false;
  const { client, watch } = registration;
  removeFrom(watch.registrations, registration);
  if (watch.registrations.length === 0) {
    watch.removed = true;
    client.watches.delete(watch.query);
  }
}

export function listenerCount(client: Client): number {
  let count = 0;
  for (const watch of state(client).watches.values()) {
    count += watch.registrations.length;
  }
  return count;
}

async function runWatch(
  client: ClientState,
  watch: WatchState,
  signal: AbortSignal,
): Promise<void> {
  while (!watch.removed) {
    const generation = watch.generation;
    let response: Response;
    try {
      response = await client.net.request(
        { method: "GET", origin: client.origin, path: watch.query, body: "" },
        signal,
      );
    } catch (error) {
      if (
        error instanceof NetError &&
        (error.kind === "cancelled" || error.kind === "closed")
      ) {
        return;
      }
      await client.clock.nextTurn();
      continue;
    }
    if (watch.removed || response.status !== 200) continue;
    const update = decodeUpdate(response.body);
    if (update !== undefined) applyUpdate(client, watch.query, generation, update);
  }
}

/**
 * Delivers `update`, fetched at `generation`, to the listeners on `query`.
 * Returns whether it was delivered (not discarded as stale).
 */
export function applyUpdate(
  client: Client,
  query: string,
  generation: number,
  update: Update,
): boolean {
  const watch = state(client).watches.get(query);
  if (watch === undefined) return false;
  if (generation !== watch.generation || update.seq <= watch.lastSeq) {
    return false;
  }
  watch.lastSeq = update.seq;
  for (const registration of [...watch.registrations]) {
    if (watch.generation === generation && registration.open) {
      registration.listener(update.rows);
    }
  }
  return true;
}

// ---------------------------------------------------------------------------
// Decoding.

const utf8 = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });

/** Parses a `200` body; returns undefined on any decode failure. */
export function decodeUpdate(body: Uint8Array): Update | undefined {
  let text: string;
  try {
    text = utf8.decode(body);
  } catch {
    return undefined;
  }
  if (!text.endsWith("\n")) return undefined;
  const [header = "", ...lines] = text.slice(0, -1).split("\n");
  const match = /^seq=(\d+)$/.exec(header);
  if (match === null) return undefined;
  const seq = Number(match[1]);
  if (!Number.isSafeInteger(seq)) return undefined;
  const rows: Row[] = [];
  for (const line of lines) {
    if (!line.startsWith("row=") || line.length === "row=".length) {
      return undefined;
    }
    rows.push(line.slice("row=".length));
  }
  return { seq, rows };
}

// ---------------------------------------------------------------------------
// Writes.

const lenientUtf8 = new TextDecoder();

/** Performs a write inside the client's scope. */
export async function write(
  client: Client,
  key: string,
  body: string,
): Promise<WriteOutcome> {
  const self = state(client);
  if (!self.scope.isOpen()) return { kind: "cancelled" };
  return self.scope.spawn((signal) => performWrite(self, key, body, signal));
}

async function performWrite(
  client: ClientState,
  key: string,
  body: string,
  signal: AbortSignal,
): Promise<WriteOutcome> {
  const entry: PendingWrite = { key, generation: ++client.writeGeneration };
  client.pendingWrites.push(entry);
  try {
    if (signal.aborted) return { kind: "cancelled" };
    const request: Request = { method: "POST", origin: client.origin, path: key, body };
    try {
      const reply = await client.net.request(request, signal);
      return {
        kind: "committed",
        receipt: { status: reply.status, body: lenientUtf8.decode(reply.body) },
      };
    } catch (error) {
      if (!(error instanceof NetError)) throw error;
      if (error.kind === "refused") return { kind: "failed", error: error.kind };
      const ticket = { origin: client.origin, key, generation: entry.generation };
      const obligation = new UnknownObligation(client.net, client.scope, ticket);
      client.scope.own(obligation);
      return { kind: "unknown", obligation };
    }
  } finally {
    removeFrom(client.pendingWrites, entry);
  }
}

/**
 * A write that may or may not have taken effect. Must be discharged exactly
 * once, by `accept`, `transfer` or `resolve`, before its scope ends.
 */
export class UnknownObligation implements Obligation {
  readonly #net: Net;
  readonly #scope: ScopeHandle;
  #state: "open" | "resolving" | "discharged" = "open";
  #reason: string | undefined;

  constructor(net: Net, scope: ScopeHandle, readonly ticket: WriteTicket) {
    this.#net = net;
    this.#scope = scope;
  }

  get discharged(): boolean {
    return this.#state === "discharged";
  }

  /** The reason given to `accept`, if it was accepted. */
  get reason(): string | undefined {
    return this.#reason;
  }

  /** The application takes the uncertainty. */
  accept(reason: string): void {
    this.#claim();
    this.#reason = reason;
    this.#state = "discharged";
  }

  /** Hands the obligation to `resolver`. Returns false (still owned) if it refuses. */
  transfer(resolver: ResolverHandle): boolean {
    this.#claim();
    if (!resolver.adopt(this.ticket)) return false;
    this.#state = "discharged";
    return true;
  }

  /** Asks the network; hands the obligation back if the question is cancelled. */
  async resolve(
    query: ResolutionQuery = "ask",
  ): Promise<Resolution | UnknownObligation> {
    this.#claim();
    this.#state = "resolving";
    try {
      const resolution = await this.#net.resolve(this.ticket, query, this.#scope.signal);
      this.#state = "discharged";
      return resolution;
    } catch (error) {
      this.#state = "open";
      if (error instanceof NetError && error.kind === "cancelled") return this;
      throw error;
    }
  }

  #claim(): void {
    if (this.#state !== "open") {
      throw new Error(`obligation is already ${this.#state}`);
    }
  }
}
