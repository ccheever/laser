import { describe, expect, test } from "bun:test";
import {
  ClosedError,
  applyUpdate,
  createClient,
  listenerCount,
  observe,
  unsubscribe,
  write,
  type Client,
  type Listener,
  type Subscription,
  type UnknownObligation,
  type WriteOutcome,
} from "../src/client.ts";
import {
  Resolver,
  Scope,
  fakeConsole,
  fakeNet,
  scheduler,
  type FakeNet,
} from "../src/harness.ts";

const ORIGIN = "https://example.test";

function setup() {
  const scope = new Scope();
  const net = fakeNet();
  const console = fakeConsole();
  const client = createClient(scope.handle(), net, scheduler, ORIGIN);
  const printing = (text: string): Listener => () => console.print(text);
  return { scope, net, console, client, printing };
}

/** Answers every remaining request with a retired update until none are pending. */
async function drain(net: FakeNet): Promise<void> {
  await scheduler.yield();
  while (net.pending() > 0) {
    net.respond(200, "seq=99\nrow=retired\n");
    await scheduler.yield();
  }
}

function watchOf(client: Client, query: string) {
  const watch = client.watches.get(query);
  if (watch === undefined) throw new Error(`no watch on ${query}`);
  return watch;
}

async function unknownWrite(client: Client, net: FakeNet): Promise<UnknownObligation> {
  net.loseAcknowledgement();
  const outcome = await write(client, "/write", "payload");
  if (outcome.kind !== "unknown") throw new Error(`expected unknown, got ${outcome.kind}`);
  return outcome.obligation;
}

describe("subscriptions", () => {
  test("1. one update in registration order", async () => {
    const { net, console, client, printing } = setup();
    const a = observe(client, "/rows", printing("A"));
    const b = observe(client, "/rows", printing("B"));
    await scheduler.yield();
    net.respond(200, "seq=3\nrow=a\nrow=b\n");
    await scheduler.yield();
    expect(console.output()).toEqual(["A", "B"]);

    unsubscribe(a);
    unsubscribe(b);
    await scheduler.yield();
    expect(listenerCount(client)).toBe(0);
    await drain(net);
    expect(net.pending()).toBe(0);
    expect(console.output()).toEqual(["A", "B"]);
  });

  test("2. repeated updates while subscribed", async () => {
    const { net, console, client, printing } = setup();
    const sub = observe(client, "/rows", printing("update"));
    for (const seq of [1, 2, 3]) {
      await scheduler.yield();
      net.respond(200, `seq=${seq}\nrow=a\n`);
      await scheduler.yield();
    }
    expect(console.output()).toEqual(["update", "update", "update"]);

    unsubscribe(sub);
    await drain(net);
    expect(net.pending()).toBe(0);
    expect(listenerCount(client)).toBe(0);
  });

  test("3. unsubscribe fences a late completion", async () => {
    const { net, console, client, printing } = setup();
    const sub = observe(client, "/rows", printing("late"));
    await scheduler.yield();
    expect(net.pending()).toBe(1);
    unsubscribe(sub);
    net.respond(200, "seq=3\nrow=late\n");
    await scheduler.yield();
    expect(console.output()).toEqual([]);

    await drain(net);
    expect(net.pending()).toBe(0);
    expect(listenerCount(client)).toBe(0);
  });

  test("4. listener A closes B during delivery", async () => {
    const { net, console, client, printing } = setup();
    let b: Subscription | undefined;
    const a = observe(client, "/rows", () => {
      console.print("A");
      if (b !== undefined) unsubscribe(b);
    });
    b = observe(client, "/rows", printing("B"));
    await scheduler.yield();
    net.respond(200, "seq=1\nrow=a\n");
    await scheduler.yield();
    expect(console.output()).toEqual(["A"]);
    expect(b.open).toBe(false);

    unsubscribe(a);
    await drain(net);
    expect(net.pending()).toBe(0);
  });

  test("5. older generation cannot replace a newer response", async () => {
    const { net, console, client, printing } = setup();
    const a = observe(client, "/rows", printing("A"));
    const b = observe(client, "/rows", () => {});
    expect(watchOf(client, "/rows").generation).toBe(2);

    expect(applyUpdate(client, "/rows", 2, { seq: 20, rows: ["new"] })).toBe(true);
    expect(applyUpdate(client, "/rows", 1, { seq: 21, rows: ["old"] })).toBe(false);
    expect(watchOf(client, "/rows").lastSeq).toBe(20);
    expect(console.output()).toEqual(["A"]);

    unsubscribe(a);
    unsubscribe(b);
    await drain(net);
    expect(net.pending()).toBe(0);
  });

  test("6. scope cancellation closes subscriptions", async () => {
    const { scope, net, client, printing } = setup();
    const handle = scope.handle();
    const sub = observe(client, "/rows", printing("A"));
    await scheduler.yield();
    expect(net.pending()).toBe(1);

    await scope.close();
    expect(handle.isOpen()).toBe(false);
    expect(sub.open).toBe(false);
    expect(() => handle.spawn(async () => {})).toThrow(ClosedError);
    expect(() => observe(client, "/rows", printing("B"))).toThrow(ClosedError);
    expect(listenerCount(client)).toBe(0);
    await drain(net);
    expect(net.pending()).toBe(0);
  });

  test("7. unsubscribe releases the registration after drain", async () => {
    const { net, client, printing } = setup();
    const sub = observe(client, "/rows", printing("A"));
    await scheduler.yield();
    unsubscribe(sub);
    await scheduler.yield();
    expect(sub.open).toBe(false);
    expect(listenerCount(client)).toBe(0);
    await drain(net);
    expect(net.pending()).toBe(0);
  });

  test("8. same listener, two queries", async () => {
    const { net, console, client, printing } = setup();
    const listener = printing("rows");
    const first = observe(client, "/first", listener);
    const second = observe(client, "/second", listener);
    await scheduler.yield();
    unsubscribe(first);
    expect(first.open).toBe(false);
    expect(second.open).toBe(true);
    expect(listenerCount(client)).toBe(1);

    // The oldest pending request is /first's fetch; retire it before answering /second.
    expect(net.requests().map((r) => r.path)).toEqual(["/first", "/second"]);
    net.respond(200, "seq=9\nrow=retired\n");
    net.respond(200, "seq=1\nrow=a\n");
    await scheduler.yield();
    expect(console.output()).toEqual(["rows"]);

    unsubscribe(second);
    expect(listenerCount(client)).toBe(0);
    await drain(net);
    expect(net.pending()).toBe(0);
  });

  test("9. delivery re-checks generation before each callback", async () => {
    const { net, console, client, printing } = setup();
    const extra: Subscription[] = [];
    const a = observe(client, "/rows", () => {
      console.print("A");
      // Joining the watch bumps its generation.
      extra.push(observe(client, "/rows", () => {}));
    });
    const b = observe(client, "/rows", printing("B"));
    const generation = watchOf(client, "/rows").generation;
    expect(applyUpdate(client, "/rows", generation, { seq: 1, rows: ["a"] })).toBe(true);
    expect(console.output()).toEqual(["A"]);
    expect(watchOf(client, "/rows").generation).toBe(generation + 1);

    for (const sub of [a, b, ...extra]) unsubscribe(sub);
    await drain(net);
    expect(net.pending()).toBe(0);
    expect(listenerCount(client)).toBe(0);
  });
});

describe("writes", () => {
  test("10. committed write records pending state until the reply", async () => {
    const { scope, net, client } = setup();
    const outcome = write(client, "/write", "payload");
    await scheduler.yield();
    expect(client.pendingWrites).toEqual([{ key: "/write", generation: 1 }]);
    expect(net.pending()).toBe(1);
    expect(net.requests()[0]).toEqual({
      method: "POST",
      origin: ORIGIN,
      path: "/write",
      body: "payload",
    });

    net.respond(201, "committed");
    expect(await outcome).toEqual<WriteOutcome>({
      kind: "committed",
      receipt: { status: 201, body: "committed" },
    });
    expect(client.pendingWrites).toEqual([]);
    await scope.close();
  });

  test("11. failed write certifies noncommitment", async () => {
    const { scope, net, client } = setup();
    const outcome = write(client, "/write", "payload");
    await scheduler.yield();
    expect(client.pendingWrites).toHaveLength(1);
    expect(net.pending()).toBe(1);

    net.fail("refused");
    expect(await outcome).toEqual<WriteOutcome>({ kind: "failed", error: "refused" });
    expect(client.pendingWrites).toEqual([]);
    await scope.close();
  });

  test("12. lost acknowledgement, accepted", async () => {
    const { scope, net, client } = setup();
    const obligation = await unknownWrite(client, net);
    expect(client.pendingWrites).toEqual([]);
    expect(net.requests()).toHaveLength(1);
    obligation.accept("duplicate-safe write; reconciliation may retry");
    expect(obligation.discharged).toBe(true);
    await scope.close();
  });

  test("13. lost acknowledgement, transferred and drained", async () => {
    const net = fakeNet();
    const resolver = new Resolver(net);
    const scope = new Scope();
    const client = createClient(scope.handle(), net, scheduler, ORIGIN);

    const obligation = await unknownWrite(client, net);
    expect(obligation.transfer(resolver.handle())).toBe(true);
    expect(client.pendingWrites).toEqual([]);
    await scope.close();

    expect(resolver.pending()).toBe(1);
    net.resolveAs("committed");
    expect(await resolver.drain()).toEqual(["committed"]);
    expect(resolver.pending()).toBe(0);
  });

  test("13b. a closed resolver refuses and hands the obligation back", async () => {
    const { scope, net, client } = setup();
    const resolver = new Resolver(net);
    resolver.close();
    const obligation = await unknownWrite(client, net);
    expect(obligation.transfer(resolver.handle())).toBe(false);
    expect(obligation.discharged).toBe(false);
    obligation.accept("resolver unavailable");
    await scope.close();
  });

  test("14. lost acknowledgement, resolved directly", async () => {
    const { scope, net, client } = setup();
    const obligation = await unknownWrite(client, net);
    net.resolveAs("committed");
    expect(await obligation.resolve("ask")).toBe("committed");
    expect(client.pendingWrites).toEqual([]);
    expect(obligation.discharged).toBe(true);
    await scope.close();
  });

  test("15. dropped Unknown is an error", async () => {
    const { scope, net, client } = setup();
    await unknownWrite(client, net);
    await expect(scope.close()).rejects.toThrow("E_RESOURCE_UNCLOSED");
  });
});

describe("decoding", () => {
  test("malformed responses are ignored and the watch fetches again", async () => {
    const { net, console, client, printing } = setup();
    const sub = observe(client, "/rows", printing("A"));
    const malformed: (string | Uint8Array)[] = [
      "seq=1\nrow=a",
      "seq=-1\n",
      "seq=x\n",
      "sequence=1\n",
      "seq=1\nrow=\n",
      "seq=1\ncol=a\n",
      "﻿seq=1\n",
      new Uint8Array([0x73, 0x65, 0x71, 0x3d, 0x31, 0x0a, 0xff, 0x0a]),
    ];
    for (const body of malformed) {
      await scheduler.yield();
      net.respond(200, body);
    }
    await scheduler.yield();
    net.respond(500, "seq=1\nrow=a\n");
    await scheduler.yield();
    net.fail("reset");
    await scheduler.yield();
    expect(net.pending()).toBe(1);
    expect(console.output()).toEqual([]);

    net.respond(200, "seq=1\nrow=a\n");
    await scheduler.yield();
    expect(console.output()).toEqual(["A"]);
    unsubscribe(sub);
    await drain(net);
    expect(net.pending()).toBe(0);
  });
});
