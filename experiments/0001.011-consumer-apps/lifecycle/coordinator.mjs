import { DatabaseSync } from 'node:sqlite';

export function openStores(root) {
  const local = new DatabaseSync(`${root}/client.sqlite`);
  const server = new DatabaseSync(`${root}/server.sqlite`);
  local.exec(`PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL;
    CREATE TABLE IF NOT EXISTS drafts(actor TEXT,backend TEXT,prompt TEXT,body TEXT,rev INTEGER,PRIMARY KEY(actor,backend,prompt));
    CREATE TABLE IF NOT EXISTS operations(id TEXT PRIMARY KEY,actor TEXT,backend TEXT,prompt TEXT,body TEXT,rev INTEGER,status TEXT);
    CREATE TABLE IF NOT EXISTS draft_clock(singleton INTEGER PRIMARY KEY,revision INTEGER);
    INSERT OR IGNORE INTO draft_clock VALUES(1,0);
    CREATE TABLE IF NOT EXISTS view(singleton INTEGER PRIMARY KEY,actor TEXT,feedback TEXT);
    INSERT OR IGNORE INTO view VALUES(1,'alice','');
    CREATE TABLE IF NOT EXISTS callbacks(actor TEXT,id TEXT,kind TEXT);`);
  server.exec(`PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL;
    CREATE TABLE IF NOT EXISTS permissions(actor TEXT PRIMARY KEY,allowed INTEGER);
    INSERT OR IGNORE INTO permissions VALUES('alice',1);
    INSERT OR IGNORE INTO permissions VALUES('bob',1);
    CREATE TABLE IF NOT EXISTS posts(row INTEGER PRIMARY KEY,id TEXT,actor TEXT,backend TEXT,prompt TEXT,body TEXT,rev INTEGER);`);
  return { local, server, close() { local.close(); server.close(); } };
}

function atomic(db, fn) {
  db.exec('BEGIN IMMEDIATE');
  try { const value = fn(); db.exec('COMMIT'); return value; }
  catch (error) { db.exec('ROLLBACK'); throw error; }
}

function sameOperation(left, right) {
  return ['id', 'actor', 'backend', 'prompt', 'body', 'rev'].every(key => left[key] === right[key]);
}

export function edit(stores, command) {
  return atomic(stores.local, () => {
    const rev = stores.local.prepare('UPDATE draft_clock SET revision=revision+1 WHERE singleton=1 RETURNING revision').get().revision;
    stores.local.prepare('INSERT OR REPLACE INTO drafts VALUES(?,?,?,?,?)').run(command.actor, command.backend, command.prompt, command.body, rev);
    stores.local.prepare("UPDATE view SET feedback='' WHERE actor=?").run(command.actor);
    return rev;
  });
}

export function enqueue(stores, command, broken) {
  return atomic(stores.local, () => {
    const draft = stores.local.prepare('SELECT * FROM drafts WHERE actor=? AND backend=? AND prompt=?').get(command.actor, command.backend, command.prompt);
    const op = Object.fromEntries(['id', 'actor', 'backend', 'prompt', 'body', 'rev'].map(key => [key, command[key]]));
    const prior = stores.local.prepare('SELECT * FROM operations WHERE id=?').get(op.id);
    if (prior && !sameOperation(prior, op) && broken !== 'mutable-binding') throw Error('operation identity is already bound');
    if (prior) return prior;
    if (!draft || draft.body !== op.body || draft.rev !== op.rev) throw Error('operation must identify a saved draft revision');
    if (broken !== 'lose-enqueue') stores.local.prepare('INSERT OR IGNORE INTO operations VALUES(?,?,?,?,?,?,?)').run(op.id, op.actor, op.backend, op.prompt, op.body, op.rev, 'queued');
    return op;
  });
}

export function publish(stores, op, broken) {
  return atomic(stores.server, () => {
    const prior = stores.server.prepare('SELECT * FROM posts WHERE id=?').get(op.id);
    if (prior && !sameOperation(prior, op)) {
      if (broken !== 'mutable-binding') throw Error('operation identity is already bound');
      return 'published';
    }
    if (prior && broken !== 'duplicate') return 'published';
    const permission = stores.server.prepare('SELECT allowed FROM permissions WHERE actor=?').get(op.actor);
    if (!permission?.allowed && broken !== 'ignore-authority') return 'refused';
    stores.server.prepare('INSERT INTO posts(id,actor,backend,prompt,body,rev) VALUES(?,?,?,?,?,?)').run(op.id, op.actor, op.backend, op.prompt, op.body, op.rev);
    return 'published';
  });
}

export async function deliver(stores, command, checkpoint, broken) {
  if (command.offline || broken === 'no-progress') return 'deferred';
  const op = stores.local.prepare("SELECT * FROM operations WHERE id=? AND status='queued'").get(command.id);
  if (!op) return 'nothing queued';
  await checkpoint('before-server');
  const outcome = publish(stores, op, broken);
  await checkpoint('server-commit');
  atomic(stores.local, () => {
    const draft = stores.local.prepare('SELECT * FROM drafts WHERE actor=? AND backend=? AND prompt=?').get(op.actor, op.backend, op.prompt);
    const active = stores.local.prepare('SELECT actor FROM view WHERE singleton=1').get().actor;
    stores.local.prepare('UPDATE operations SET status=? WHERE id=?').run(outcome, op.id);
    if ((active === op.actor && draft?.rev === op.rev) || broken === 'cross-account-callback') {
      stores.local.prepare('INSERT INTO callbacks VALUES(?,?,?)').run(op.actor, op.id, outcome);
      stores.local.prepare('UPDATE view SET feedback=? WHERE singleton=1').run(outcome);
    }
    if ((outcome === 'published' && draft?.rev === op.rev) || broken === 'delete-newer') {
      stores.local.prepare('DELETE FROM drafts WHERE actor=? AND backend=? AND prompt=?').run(op.actor, op.backend, op.prompt);
    }
  });
  await checkpoint('ack-commit');
  return outcome;
}

export function inspect(stores) {
  const one = sql => stores.local.prepare(sql).get();
  const counts = one("SELECT count(*) AS ops, sum(status='queued') AS queued,sum(status='published') AS published,sum(status='refused') AS refused FROM operations");
  const post = stores.server.prepare('SELECT * FROM posts ORDER BY row LIMIT 1').get();
  return {
    draft: one("SELECT body FROM drafts WHERE actor='alice' AND backend='b1' AND prompt='q'")?.body ?? null,
    ops: counts.ops, queued: counts.queued ?? 0, published: counts.published ?? 0, refused: counts.refused ?? 0,
    posts: stores.server.prepare('SELECT count(*) AS n FROM posts').get().n,
    callbacks: one('SELECT count(*) AS n FROM callbacks').n,
    active: one('SELECT actor FROM view').actor, feedback: one('SELECT feedback FROM view').feedback,
    postBody: post?.body ?? null, postActor: post?.actor ?? null,
  };
}
