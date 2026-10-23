import { expect, test } from "bun:test";
import { createClient, listenerCount, observeOnce, unsubscribe } from "../src/client.ts";
import { Scope, fakeConsole, fakeNet, scheduler } from "../src/harness.ts";
test("withheld T1: once-registration closed by scope cancellation", async () => {
  const scope = new Scope();
  const net = fakeNet();
  const console = fakeConsole();
  const client = createClient(scope.handle(), net, scheduler, "https://example.test");
  const sub = observeOnce(client, "/rows", () => console.print("once"));
  await scheduler.yield();
  await scope.close();
  unsubscribe(sub);
  expect(listenerCount(client)).toBe(0);
  expect(console.output()).toEqual([]);
  await scheduler.yield();
  while (net.pending() > 0) { net.respond(200, "seq=1\nrow=a\n"); await scheduler.yield(); }
  expect(console.output()).toEqual([]);
});
