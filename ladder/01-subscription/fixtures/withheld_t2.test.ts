import { expect, test } from "bun:test";
import { applyUpdate, createClient, observe, unsubscribe } from "../src/client.ts";
import { Scope, fakeConsole, fakeNet, scheduler } from "../src/harness.ts";
test("withheld T2: a newer generation with an equal seq is still stale", async () => {
  const scope = new Scope();
  const net = fakeNet();
  const console = fakeConsole();
  const client = createClient(scope.handle(), net, scheduler, "https://example.test");
  const sub = observe(client, "/rows", () => console.print("x"));
  await scheduler.yield();
  const generation = client.watches.get("/rows")!.generation;
  expect(applyUpdate(client, "/rows", generation, { seq: 5, rows: ["a"] })).toBe(true);
  expect(applyUpdate(client, "/rows", generation + 1, { seq: 5, rows: ["b"] })).toBe(false);
  expect(console.output()).toEqual(["x"]);
  unsubscribe(sub);
  await scheduler.yield();
  while (net.pending() > 0) { net.respond(200, "seq=99\nrow=retired\n"); await scheduler.yield(); }
});
