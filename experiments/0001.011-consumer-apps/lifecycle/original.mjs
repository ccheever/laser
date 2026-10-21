import { DatabaseSync } from 'node:sqlite';
import * as drafts from './drafts.ts';

export function adapter(root, beforeTransaction = async () => {}) {
  return { sqlite: { async open() {
    const db = new DatabaseSync(`${root}/original.sqlite`);
    return {
      async execute(sql, params = []) { db.prepare(sql).run(...params); },
      async query(sql, params = []) {
        const statement = db.prepare(sql);
        statement.setReturnArrays(true);
        return { rows: statement.all(...params) };
      },
      async transaction(statements) {
        await beforeTransaction(statements);
        db.exec('BEGIN IMMEDIATE');
        try {
          for (const { sql, params } of statements) db.prepare(sql).run(...params);
          db.exec('COMMIT');
        } catch (error) { db.exec('ROLLBACK'); throw error; }
      },
      async close() { db.close(); },
    };
  } } };
}

export async function originalReopen(root) {
  const storage = adapter(root);
  return {
    reopened: await drafts.readDraft(storage, 'overlap', 'alice', 'q'),
    partitions: await Promise.all([
      drafts.readDraft(storage, 'b1', 'alice', 'q'),
      drafts.readDraft(storage, 'b1', 'bob', 'q'),
      drafts.readDraft(storage, 'b2', 'alice', 'q'),
    ]),
  };
}

export async function probeOriginal(root, runChild) {
  let release;
  let reached;
  const entered = new Promise(resolve => { reached = resolve; });
  const held = new Promise(resolve => { release = resolve; });
  const order = [];
  const storage = adapter(root, async statements => {
    if (statements[1].params[3] === 'old') { reached(); await held; order.push('old-after-new'); }
    else order.push('new-first');
  });
  const old = drafts.writeDraft(storage, 'overlap', 'alice', 'q', 'old');
  await entered;
  await drafts.writeDraft(storage, 'overlap', 'alice', 'q', 'new');
  release();
  await old;
  const db = new DatabaseSync(`${root}/original.sqlite`);
  const overlap = db.prepare("SELECT body FROM drafts WHERE backend='overlap'").get().body;
  db.close();
  await drafts.writeDraft(storage, 'b1', 'alice', 'q', 'alice-b1');
  await drafts.writeDraft(storage, 'b1', 'bob', 'q', 'bob-b1');
  await drafts.writeDraft(storage, 'b2', 'alice', 'q', 'alice-b2');
  const reopened = await runChild({ kind: 'original-reopen' });
  const saved = await drafts.savedVersion(storage, 'overlap', 'alice', 'q');
  await drafts.markPublished(storage, 'overlap', 'alice', 'q', saved.version);
  const publishedBeforeEdit = (await drafts.savedVersion(storage, 'overlap', 'alice', 'q')).published;
  await drafts.writeDraft(storage, 'overlap', 'alice', 'q', 'later');
  await drafts.markPublished(storage, 'overlap', 'alice', 'q', saved.version);
  const staleMarkerAfterEdit = (await drafts.savedVersion(storage, 'overlap', 'alice', 'q')).published;
  return { overlap, ...reopened, publishedBeforeEdit, staleMarkerAfterEdit, order };
}
