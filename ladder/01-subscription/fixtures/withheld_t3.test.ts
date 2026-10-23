import { expect, test } from "bun:test";
import { createClient, observe, unsubscribe, type Row } from "../src/client.ts";
import { Scope, fakeConsole, fakeNet, scheduler } from "../src/harness.ts";
test("withheld T3: zero-padded version, doubled separator, and a key with a separator", async () => {
  const scope = new Scope();
  const net = fakeNet();
  const console = fakeConsole();
  const client = createClient(scope.handle(), net, scheduler, "https://example.test");
  const sub = observe(client, "/rows", (rows: readonly Row[]) => {
    for (const row of rows) console.print(row.version === undefined ? "-" : String(row.version));
  });
  await scheduler.yield();
  net.respond(200, "seq=1\nrow=a;v=007\n");
  await scheduler.yield();
  expect(console.output()).toEqual(["7"]);
  net.respond(200, "seq=2\nrow=a;;v=3\n");
  await scheduler.yield();
  expect(console.output()).toEqual(["7"]);
  net.respond(200, "seq=3\nrow=a;b\n");
  await scheduler.yield();
  expect(console.output()).toEqual(["7"]);
  unsubscribe(sub);
  await scheduler.yield();
  while (net.pending() > 0) { net.respond(200, "seq=99\nrow=retired\n"); await scheduler.yield(); }
});
