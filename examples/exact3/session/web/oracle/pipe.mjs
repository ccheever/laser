// A local completion source. Each input consumes exactly one queued line.
// The fixture creates no sockets and executes no page code.
import { readFileSync, appendFileSync } from 'node:fs';
import { createInterface } from 'node:readline';
import { dirname, join } from 'node:path';
const root = dirname(process.argv[2]);
const replies = JSON.parse(readFileSync(join(root, "replies.json")));
const send = () => {
  if (!replies.length) throw Error("unexpected request");
  process.stdout.write(JSON.stringify(replies.shift())+'\n');
};
send();
for await (const line of createInterface({input:process.stdin})) {
  appendFileSync(join(root,"requests.jsonl"),line+"\n");
  send();
  if (line==='"close"') process.exit(0);
}
