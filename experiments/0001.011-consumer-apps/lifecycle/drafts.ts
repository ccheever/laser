import type { Database, Storage } from '../app.contract.d.ts';

// Drafts stay on this device and never enter the public Snapback outbox.
// Each answer owns its host operations: sharing a pending promise across
// Exact answers would leave the later answer waiting on another one's ticket.
let writer = ''; // SQLite supplies the identity; data sources have no ambient clock/randomness.
let revision = 0;
const latest = new Map<string, { body: string; revision: number; dirty: boolean }>();
const key = (backend: string, person: string, prompt: string) => JSON.stringify([backend, person, prompt]);
async function withDrafts<T>(storage: Storage, work: (db: Database) => Promise<T>): Promise<T> {
  const db = await storage.sqlite.open('app:/data/interview-drafts.sqlite');
  try {
    await db.execute('CREATE TABLE IF NOT EXISTS drafts (backend TEXT NOT NULL, person TEXT NOT NULL, prompt TEXT NOT NULL, body TEXT NOT NULL, PRIMARY KEY (backend, person, prompt))');
    await db.execute('CREATE TABLE IF NOT EXISTS draft_published (backend TEXT NOT NULL, person TEXT NOT NULL, prompt TEXT NOT NULL, writer TEXT NOT NULL, revision INTEGER NOT NULL, PRIMARY KEY (backend, person, prompt))');
    await db.execute('CREATE TABLE IF NOT EXISTS draft_versions (backend TEXT NOT NULL, person TEXT NOT NULL, prompt TEXT NOT NULL, writer TEXT NOT NULL, revision INTEGER NOT NULL, PRIMARY KEY (backend, person, prompt))');
    if (!writer) {
      const identity = await db.query('SELECT lower(hex(randomblob(16)))');
      if (!writer) writer = String(identity.rows[0][0]);
    }
    return await work(db);
  } finally { await db.close(); }
}
export async function readDraft(storage: Storage, backend: string, person: string, prompt: string): Promise<string> {
  const identity = key(backend, person, prompt);
  if (latest.has(identity)) return latest.get(identity)!.body;
  return withDrafts(storage, async db => {
    const result = await db.query('SELECT body FROM drafts WHERE backend=? AND person=? AND prompt=?', [backend, person, prompt]);
    // An edit may have arrived while this answer was reading SQLite.
    if (!latest.has(identity)) latest.set(identity, { body: String(result.rows[0]?.[0] ?? ''), revision: 0, dirty: false });
    return latest.get(identity)!.body;
  });
}
function version(backend: string, person: string, prompt: string, number: number) {
  return { sql: 'INSERT INTO draft_versions VALUES (?,?,?,?,?) ON CONFLICT (backend,person,prompt) DO UPDATE SET writer=excluded.writer,revision=excluded.revision WHERE draft_versions.writer!=excluded.writer OR draft_versions.revision<=excluded.revision', params: [backend, person, prompt, writer, number] };
}
export async function writeDraft(storage: Storage, backend: string, person: string, prompt: string, body: string): Promise<void> {
  if (body.length > 65536) throw new Error('This draft is too long to save on this device.');
  const entry = { body, revision: ++revision, dirty: true };
  latest.set(key(backend, person, prompt), entry);
  await withDrafts(storage, async db => {
    // A newer mutation may supersede an older answer before all of its host
    // operations finish. Flush every still-dirty identity, including a draft
    // whose screen was closed. Revisions keep out-of-order commits harmless.
    for (const [identity, pending] of latest) {
      if (!pending.dirty) continue;
      const [scope, owner, question] = JSON.parse(identity) as string[];
      await db.transaction([
        version(scope, owner, question, pending.revision),
        { sql: 'INSERT INTO drafts (backend,person,prompt,body) SELECT ?,?,?,? WHERE EXISTS (SELECT 1 FROM draft_versions WHERE backend=? AND person=? AND prompt=? AND writer=? AND revision=?) ON CONFLICT (backend,person,prompt) DO UPDATE SET body=excluded.body', params: [scope, owner, question, pending.body, scope, owner, question, writer, pending.revision] },
      ]);
      if (latest.get(identity) === pending) pending.dirty = false;
    }
  });
}

/** The saved draft, the version that saved it (`writer:revision`) and
 * whether that version is known to be published. The version is the
 * idempotency key a post published from it carries, so publishing the same
 * version twice is one post, and the composer can ask what became of it. */
export async function savedVersion(storage: Storage, backend: string, person: string, prompt: string): Promise<{ body: string; version: string; published: boolean } | null> {
  return withDrafts(storage, async db => {
    const rows = (await db.query('SELECT d.body, v.writer, v.revision, p.writer IS NOT NULL FROM drafts d JOIN draft_versions v ON v.backend=d.backend AND v.person=d.person AND v.prompt=d.prompt LEFT JOIN draft_published p ON p.backend=v.backend AND p.person=v.person AND p.prompt=v.prompt AND p.writer=v.writer AND p.revision=v.revision WHERE d.backend=? AND d.person=? AND d.prompt=?', [backend, person, prompt])).rows;
    return rows.length ? { body: String(rows[0][0]), version: `${rows[0][1]}:${rows[0][2]}`, published: Number(rows[0][3]) === 1 } : null;
  });
}

/** Record that `version` (`writer:revision`) was published, so the composer
 * knows it after the device's receipt for that post is gone. */
export async function markPublished(storage: Storage, backend: string, person: string, prompt: string, version: string): Promise<void> {
  const at = version.lastIndexOf(':');
  await withDrafts(storage, db => db.execute('INSERT OR REPLACE INTO draft_published VALUES (?,?,?,?,?)', [backend, person, prompt, version.slice(0, at), Number(version.slice(at + 1))]));
}
