// @ref LLP 0001.016#46-generated-interfaces-loading-replacement-and-replay — process-isolated designated state, pinned pending callbacks.
import {fork} from 'node:child_process';
import {once} from 'node:events';
import {fileURLToPath} from 'node:url';
import {createHash} from 'node:crypto';

const filename = fileURLToPath(import.meta.url);
const body = (field, increment) => `state.${field} += ${increment}; state.sum += payload; return {value:state.${field},sum:state.sum};`;

function domainWorker() {
  let state, generation, schema, increment, executable;
  process.on('message', message => {
    const {id, operation} = message;
    try {
      let result;
      if (operation === 'initialize') {
        ({state, generation, schema, increment} = message);
        if (message.trap === 'construction') { state.count = 999; throw Error('construction trap after mutation'); }
        if (message.migrate) {
          state.total = state.count;
          if (message.trap === 'migration') { state.count = 999; throw Error('migration trap after mutation'); }
          delete state.count;
          schema = 2;
        }
        const source = body(schema === 2 ? 'total' : 'count', increment);
        executable = new Function('state', 'payload', source);
        result = {state, generation, schema, source, source_bytes: Buffer.byteLength(source),
          source_sha256: createHash('sha256').update(source).digest('hex')};
      } else if (operation === 'shared-trap') {
        // Deliberate shared-domain candidate: copied JSON transport is bypassed here.
        if (message.trap === 'migration') state.total = state.count;
        state.count = 999;
        throw Error(`${message.trap} trap after shared mutation`);
      } else if (operation === 'call') {
        result = executable(state, message.payload);
      } else if (operation === 'inspect') {
        result = {state, generation, schema, memory: process.memoryUsage(), cpu: process.cpuUsage()};
      } else if (operation === 'close') {
        result = {memory: process.memoryUsage(), cpu: process.cpuUsage()};
      } else throw Error('unknown operation');
      process.send({id, ok: true, result}, () => { if (operation === 'close') process.disconnect(); });
    } catch (error) {
      if (message.hold_reply && operation === 'shared-trap') {
        process.send({barrier: 'shared-trap-reply-held', id});
      } else process.send({id, ok: false, error: error.message, mutated_state: state});
    }
  });
}

function producerWorker() {
  process.send({ready: true, pid: process.pid});
  process.once('message', message => {
    if (message.operation !== 'release') throw Error('producer barrier protocol');
    const bytes = JSON.stringify({operation: 'op-1', payload: 13}) + '\n';
    process.stdout.write(bytes + bytes, () => process.disconnect());
  });
}

function ledger(event) { process.stderr.write(JSON.stringify(event) + '\n'); }

class HostStopped extends Error {
  constructor() { super('host shutdown requested'); this.name = 'HostStopped'; }
}

class Host {
  constructor(terminationCheck = false) {
    this.children = new Set(); this.launched = []; this.processes = []; this.serial = 0;
    this.stopping = false; this.shutdown = null; this.abort = new AbortController();
    this.terminationCheck = terminationCheck; this.boundary = null;
  }
  requireRunning() { if (this.stopping) throw new HostStopped(); }
  spawn(mode) {
    this.requireRunning();
    const child = fork(filename, [mode], {silent: true});
    const record = {pid: child.pid, mode, command: [process.execPath, filename, mode]};
    ledger({event: 'spawn', ...record});
    this.processes.push(record);
    this.children.add(child);
    this.launched.push(child);
    child.stderr.on('data', data => process.stderr.write(data));
    child.closed = new Promise(resolve => child.once('close', (code, signal) => {
      record.exit_status = code; record.signal = signal;
      this.children.delete(child);
      ledger({event: 'exit', pid: child.pid, code, signal});
      resolve();
    }));
    return child;
  }
  async domain(generation, state, options = {}) {
    const child = this.spawn('--domain');
    const pending = new Map();
    child.on('message', message => {
      if (message.barrier) {
        this.boundary = {label: message.barrier, domain_pid: child.pid, host_pid: process.pid};
        ledger({event: 'termination-boundary', ...this.boundary});
        return;
      }
      const resolve = pending.get(message.id);
      if (resolve) { pending.delete(message.id); resolve(message); }
    });
    child.once('close', () => {
      for (const resolve of pending.values()) resolve({ok: false, error: 'domain exited before reply'});
      pending.clear();
    });
    const domain = {child, generation, pending_callbacks: 0, closed: false, damaged: false};
    domain.rpc = async (operation, extra = {}) => {
      this.requireRunning();
      if (domain.closed || !child.connected) return {ok: false, error: 'entry into retired domain'};
      const id = ++this.serial;
      const response = new Promise(resolve => pending.set(id, resolve));
      child.send({id, operation, ...extra});
      const result = await response;
      this.requireRunning();
      return result;
    };
    domain.initialized = await domain.rpc('initialize', {state, generation, schema: 1,
      increment: generation === 1 ? 1 : 2, ...options});
    return domain;
  }
  async close(domain) {
    if (domain.closed) return;
    const response = await domain.rpc('close');
    domain.close_observation = response;
    domain.closed = true;
    await domain.child.closed;
  }
  cleanup(signal = 'SIGTERM') {
    if (this.shutdown) return this.shutdown;
    // Set the fence before any await: an RPC resumed by child exit cannot fork a restart.
    this.stopping = true;
    this.abort.abort();
    ledger({event: 'shutdown-start', pid: process.pid, live_pids: [...this.children].map(c => c.pid)});
    const owned = [...this.children];
    for (const child of owned) {
      ledger({event: 'signal', pid: child.pid, signal});
      child.kill(signal);
    }
    this.shutdown = Promise.all(this.launched.map(child => child.closed)).then(() => {
      ledger({event: 'shutdown-complete', pid: process.pid, live_pids: [...this.children].map(c => c.pid)});
    });
    return this.shutdown;
  }
}

const cases = [
  {name: 'live-callback', mode: 'none'},
  {name: 'declared-state', mode: 'preserve'},
  {name: 'reset', mode: 'reset'},
  {name: 'migrate', mode: 'migrate'},
  {name: 'reject-import', mode: 'preserve', import_identity: 'host-api-2'},
  {name: 'reject-state', mode: 'preserve', schema: 2},
  {name: 'construction-isolated', mode: 'trap', trap: 'construction', isolation: 'process'},
  {name: 'migration-isolated', mode: 'trap', trap: 'migration', isolation: 'process'},
  {name: 'construction-shared-restart', mode: 'trap', trap: 'construction', isolation: 'shared'},
  {name: 'migration-shared-restart', mode: 'trap', trap: 'migration', isolation: 'shared'},
  {name: 'broken-shared-construction', mode: 'trap', trap: 'construction', isolation: 'shared', bug: 'continue'},
  {name: 'broken-shared-migration', mode: 'trap', trap: 'migration', isolation: 'shared', bug: 'continue'},
  {name: 'broken-stale-entry', mode: 'preserve', bug: 'stale'},
  {name: 'broken-early-retirement', mode: 'preserve', bug: 'retire'},
  {name: 'broken-duplicate-delivery', mode: 'none', bug: 'duplicate'},
  {name: 'broken-incompatible-activation', mode: 'preserve', import_identity: 'host-api-2', bug: 'activate'},
];

async function trial(host, spec, repetition) {
  host.requireRunning();
  const trace = [], domains = [];
  const record = (event, fields = {}) => trace.push({index: trace.length, event, ...fields});
  const spawnDomain = async (generation, state, options) => {
    const domain = await host.domain(generation, state, options);
    domains.push(domain);
    record('domain', {pid: domain.child.pid, generation, initialization: domain.initialized});
    return domain;
  };
  let current = await spawnDomain(1, {count: 5, salt: 17, sum: 0});
  const old = current;
  const enter = async (domain, source, payload = 0) => {
    const result = await domain.rpc('call', {payload});
    record('entry', {generation: domain.generation, source, damaged: domain.damaged,
                     retired: domain.closed, payload, result});
    return result;
  };
  await enter(old, 'initial');
  const producer = host.spawn('--producer');
  const [ready] = await once(producer, 'message', {signal: host.abort.signal});
  host.requireRunning();
  if (!ready.ready || ready.pid !== producer.pid) throw Error('producer did not establish barrier');
  old.pending_callbacks++;
  const operation = {owner: old, done: false, metadata: {generation: 1, code_pid: old.child.pid}};
  record('pending', {producer_pid: producer.pid, owner_pid: old.child.pid, generation: 1});
  let chain = Promise.resolve(), buffer = '', callbackFailure;
  const deliver = async line => {
    host.requireRunning();
    const packet = JSON.parse(line);
    record('host-callback', {packet});
    if (operation.done && spec.bug !== 'duplicate') { record('duplicate-rejected'); return; }
    if (!operation.metadata) {
      record('completion-metadata-disposed');
    } else if (operation.owner.generation !== current.generation && spec.bug !== 'stale') {
      record('stale-rejected', {generation: operation.owner.generation});
    } else if (operation.owner.damaged && spec.bug !== 'continue') {
      record('damaged-rejected');
    } else {
      await enter(operation.owner, 'callback', packet.payload);
      record('delivered', {generation: operation.owner.generation, packet});
    }
    if (!operation.done) operation.owner.pending_callbacks--;
    operation.done = true;
    operation.metadata = spec.bug === 'duplicate' ? operation.metadata : null;
    if (old !== current && old.pending_callbacks === 0 && !old.closed) {
      await host.close(old);
      record('retired', {generation: 1, pending: old.pending_callbacks});
    }
  };
  producer.stdout.on('data', data => {
    buffer += data;
    let newline;
    while ((newline = buffer.indexOf('\n')) >= 0) {
      const line = buffer.slice(0, newline);
      buffer = buffer.slice(newline + 1);
      chain = chain.then(() => deliver(line)).catch(error => { callbackFailure ??= error; });
    }
  });
  const pauseStart = process.hrtime.bigint(), cpuStart = process.cpuUsage();
  record('ingress-stopped');
  const snapshotObservation = (await old.rpc('inspect')).result;
  const snapshot = snapshotObservation.state;
  const requested = {import_identity: spec.import_identity ?? 'host-api-1',
    schema: spec.schema ?? (spec.mode === 'migrate' ? 2 : 1)};
  const incompatible = [];
  if (requested.import_identity !== 'host-api-1') incompatible.push('import-identity');
  if (requested.schema !== snapshotObservation.schema && spec.mode !== 'migrate' && spec.mode !== 'reset') {
    incompatible.push('state-schema');
  }
  record('compatibility', {requested, installed_import_identity: 'host-api-1',
    retained_schema: snapshotObservation.schema, errors: incompatible});
  let outcome = 'unchanged', copiedBytes = 0;
  if (spec.mode === 'trap') {
    if (spec.isolation === 'process') {
      copiedBytes = Buffer.byteLength(JSON.stringify(snapshot));
      const candidate = await spawnDomain(2, snapshot, {trap: spec.trap, migrate: spec.trap === 'migration'});
      record('candidate-trap', {isolation: 'process', observation: candidate.initialized});
      await host.close(candidate);
      outcome = 'isolated-old-resumed';
    } else {
      const observation = await old.rpc('shared-trap', {trap: spec.trap, hold_reply: host.terminationCheck});
      old.damaged = true;
      record('candidate-trap', {isolation: 'shared', observation});
      if (spec.bug === 'continue') outcome = 'unsafe-old-resumed';
      else {
        current = await spawnDomain(2, {count: 0, salt: 17, sum: 0});
        outcome = 'shared-restarted';
      }
    }
  } else if (incompatible.length && spec.bug !== 'activate') {
    record('refused', {reasons: incompatible});
    outcome = 'refused';
  } else if (spec.mode !== 'none') {
    const state = spec.mode === 'reset' ? {count: 0, salt: 17, sum: 0} : snapshot;
    copiedBytes = spec.mode === 'reset' ? 0 : Buffer.byteLength(JSON.stringify(state));
    current = await spawnDomain(2, state, {schema: requested.schema, migrate: spec.mode === 'migrate'});
    record('published', {generation: 2, import_identity: requested.import_identity, schema: requested.schema});
    outcome = spec.mode === 'migrate' ? 'migrated' : spec.mode;
  }
  if (spec.bug === 'retire') {
    operation.metadata = null;
    await host.close(old);
    record('retired', {generation: 1, pending: old.pending_callbacks});
  }
  record('ingress-resumed', {generation: current.generation});
  const usedCpu = process.cpuUsage(cpuStart);
  const pauseNs = Number(process.hrtime.bigint() - pauseStart);
  const direct = await enter(current, 'after-replacement');
  const beforeRelease = {live_domain_pids: domains.filter(d => !d.closed).map(d => d.child.pid),
                          retained_generations: domains.filter(d => !d.closed).map(d => d.generation),
                          pending_callbacks: old.pending_callbacks};
  record('release', beforeRelease);
  producer.send({operation: 'release'});
  await producer.closed;
  await chain;
  host.requireRunning();
  if (callbackFailure) throw callbackFailure;
  if (buffer.length) throw Error('incomplete callback record');
  record('producer-drained', {pid: producer.pid, exit: producer.exitCode});
  const final = await current.rpc('inspect');
  const afterCallbacks = {live_domain_pids: domains.filter(d => !d.closed).map(d => d.child.pid),
    retained_generations: domains.filter(d => !d.closed).map(d => d.generation),
    pending_callbacks: old.pending_callbacks, completion_metadata: operation.metadata !== null};
  for (const domain of domains) await host.close(domain);
  return {case: spec.name, repetition, outcome, copied_state_bytes: copiedBytes, direct, final,
    pause_ns: pauseNs, parent_cpu_ns: (usedCpu.user + usedCpu.system) * 1000, trace,
    before_release: beforeRelease, after_callbacks: afterCallbacks,
    post_drain: {live_domain_pids: domains.filter(d => !d.closed).map(d => d.child.pid),
      pending_callbacks: old.pending_callbacks, producer_exited: producer.exitCode === 0,
      parent_memory: process.memoryUsage(), domain_close_observations: domains.map(d => ({pid: d.child.pid, ...d.close_observation}))}};
}

async function main() {
  const terminationCheck = process.argv[2] === '--termination-check';
  const host = new Host(terminationCheck);
  let receivedSignal = false, trialAborted = false, abortError = null;
  const terminate = () => {
    receivedSignal = true;
    process.exitCode = 143;
    host.cleanup();
  };
  process.on('SIGTERM', terminate);
  const results = [];
  try {
    if (terminationCheck) {
      await trial(host, cases.find(spec => spec.name === 'construction-shared-restart'), 0);
      throw Error('termination check returned without SIGTERM');
    } else {
      for (let repetition = 0; repetition < 3; repetition++) {
        for (const spec of cases) results.push(await trial(host, spec, repetition));
      }
      process.stdout.write(JSON.stringify({pid: process.pid, cases: results, processes: host.processes,
        post_drain_owned_children: host.children.size, node: process.version, exec_path: process.execPath}));
    }
  } catch (error) {
    if (!receivedSignal) throw error;
    trialAborted = true;
    abortError = error.name;
    ledger({event: 'trial-aborted', pid: process.pid, error: error.name});
  } finally {
    await host.cleanup();
    if (receivedSignal) process.stdout.write(JSON.stringify({pid: process.pid, terminated: true,
      trial_aborted: trialAborted, abort_error: abortError, boundary: host.boundary,
      processes: host.processes, post_drain_owned_children: host.children.size}));
    process.removeListener('SIGTERM', terminate);
  }
}

if (process.argv[2] === '--domain') domainWorker();
else if (process.argv[2] === '--producer') producerWorker();
else main().catch(error => { process.stderr.write(error.stack + '\n'); process.exitCode = 1; });
