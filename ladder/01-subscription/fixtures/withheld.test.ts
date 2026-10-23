// Withheld schedules for the TypeScript arm (orchestrator's; not shown to the author).
import { describe, expect, test } from "bun:test";
import { ClosedError, createClient, listenerCount, observe, unsubscribe, type Listener, type Client } from "../src/client.ts";
import { Scope, fakeConsole, fakeNet, scheduler, type FakeNet } from "../src/harness.ts";

const ORIGIN = "https://example.test";
function setup() {
  const scope = new Scope();
  const net = fakeNet();
  const console = fakeConsole();
  const client = createClient(scope.handle(), net, scheduler, ORIGIN);
  const printing = (text: string): Listener => () => console.print(text);
  return { scope, net, console, client, printing };
}
async function drain(net: FakeNet): Promise<void> {
  await scheduler.yield();
  while (net.pending() > 0) {
    net.respond(200, "seq=99\nrow=retired\n");
    await scheduler.yield();
  }
}

describe("withheld", () => {
  test("W1 malformed then good", async () => {
    const { net, console, client, printing } = setup();
    const sub = observe(client, "/rows", printing("x"));
    await scheduler.yield();
    net.respond(200, "seq=x\nrow=a\n");
    await scheduler.yield();
    expect(console.output()).toEqual([]);
    expect(net.pending()).toBe(1);
    net.respond(200, "seq=1\nrow=a\n");
    await scheduler.yield();
    expect(console.output()).toEqual(["x"]);
    unsubscribe(sub);
    await drain(net);
  });
  test("W2 non-200 ignored", async () => {
    const { net, console, client, printing } = setup();
    const sub = observe(client, "/rows", printing("x"));
    await scheduler.yield();
    net.respond(500, "seq=1\nrow=a\n");
    await scheduler.yield();
    expect(console.output()).toEqual([]);
    net.respond(200, "seq=1\nrow=a\n");
    await scheduler.yield();
    expect(console.output()).toEqual(["x"]);
    unsubscribe(sub);
    await drain(net);
  });
  test("W3 duplicate seq discarded", async () => {
    const { net, console, client, printing } = setup();
    const sub = observe(client, "/rows", printing("x"));
    await scheduler.yield();
    net.respond(200, "seq=5\nrow=a\n");
    await scheduler.yield();
    net.respond(200, "seq=5\nrow=a\n");
    await scheduler.yield();
    expect(console.output()).toEqual(["x"]);
    unsubscribe(sub);
    await drain(net);
  });
  test("W4 two queries interleaved", async () => {
    const { net, console, client, printing } = setup();
    const a = observe(client, "/a", printing("a"));
    const b = observe(client, "/b", printing("b"));
    await scheduler.yield();
    expect(net.pending()).toBe(2);
    net.respond(200, "seq=1\nrow=a\n");
    net.respond(200, "seq=1\nrow=b\n");
    await scheduler.yield();
    expect(console.output()).toEqual(["a", "b"]);
    unsubscribe(a);
    unsubscribe(b);
    await drain(net);
    expect(listenerCount(client)).toBe(0);
  });
  test("W5 a listener unsubscribes another during delivery", async () => {
    const { net, console, client } = setup();
    let other: ReturnType<typeof observe> | undefined;
    const a = observe(client, "/rows", () => {
      console.print("A");
      if (other) unsubscribe(other);
    });
    other = observe(client, "/rows", () => console.print("B"));
    await scheduler.yield();
    net.respond(200, "seq=1\nrow=a\n");
    await scheduler.yield();
    expect(console.output()).toEqual(["A"]);
    expect(listenerCount(client)).toBe(1);
    unsubscribe(a);
    await drain(net);
  });
  test("W6 empty rows deliver", async () => {
    const { net, console, client } = setup();
    const sub = observe(client, "/rows", (rows) => console.print(String(rows.length)));
    await scheduler.yield();
    net.respond(200, "seq=1\n");
    await scheduler.yield();
    expect(console.output()).toEqual(["0"]);
    unsubscribe(sub);
    await drain(net);
  });
  test("W9 empty key is a decode failure", async () => {
    const { net, console, client, printing } = setup();
    const sub = observe(client, "/rows", printing("x"));
    await scheduler.yield();
    net.respond(200, "seq=1\nrow=\n");
    await scheduler.yield();
    expect(console.output()).toEqual([]);
    unsubscribe(sub);
    await drain(net);
  });
  test("W10 observe after close fails", async () => {
    const { scope, net, client, printing } = setup();
    const sub = observe(client, "/rows", printing("x"));
    await scheduler.yield();
    await scope.close();
    expect(() => observe(client, "/rows", printing("y"))).toThrow(ClosedError);
    unsubscribe(sub);
    expect(listenerCount(client)).toBe(0);
    await drain(net);
  });
});
