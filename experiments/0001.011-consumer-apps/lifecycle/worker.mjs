import { openStores, edit, enqueue, deliver, publish } from './coordinator.mjs';
import { originalReopen } from './original.mjs';

async function main() {
  const config = JSON.parse(process.argv[2]);
  const checkpoint = async name => {
    if (name !== config.pause) return;
    await new Promise(resolve => {
      process.once('message', resolve);
      process.send({ checkpoint: name, pid: process.pid });
    });
  };
  if (config.command.kind === 'original-reopen') {
    process.send({ result: await originalReopen(config.root) });
    return;
  }
  const stores = openStores(config.root);
  try {
    const command = config.command;
    let result;
    if (command.kind === 'edit') { result = edit(stores, command); await checkpoint('draft-commit'); }
    if (command.kind === 'enqueue') { result = enqueue(stores, command, config.broken); await checkpoint('enqueue-commit'); }
    if (command.kind === 'deliver') result = await deliver(stores, command, checkpoint, config.broken);
    if (command.kind === 'publish') result = publish(stores, command, config.broken);
    process.send({ result });
  } finally { stores.close(); }
}

main().catch(error => { process.send({ error: error.message }); process.exitCode = 1; });
