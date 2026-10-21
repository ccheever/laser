import type { DatabaseSync } from 'node:sqlite';
export type Row = { id: number; name: string; email: string; nickname: string | null; secretNote: string | null };
export function createStorage(db: DatabaseSync, version: 'old' | 'new', nickname: string | null): void {
  db.exec('CREATE TABLE profile (id INTEGER PRIMARY KEY, name TEXT NOT NULL, email TEXT NOT NULL)');
  db.prepare('INSERT INTO profile VALUES (?, ?, ?)').run(1, 'Ada', 'private@example.test');
  if (version === 'new') {
    migrate(db);
    db.prepare('UPDATE profile SET nickname = ?, secretNote = ? WHERE id = 1').run(nickname, 'private new field');
  }
}
export function migrate(db: DatabaseSync): void {
  // Opening old storage preserves old values; additions have explicit NULL defaults.
  const row = db.prepare("SELECT sql FROM sqlite_master WHERE name = 'profile'").get();
  if (typeof row?.sql !== 'string') throw new Error('missing profile schema');
  if (!row.sql.includes('nickname')) {
    db.exec('ALTER TABLE profile ADD COLUMN nickname TEXT DEFAULT NULL');
    db.exec('ALTER TABLE profile ADD COLUMN secretNote TEXT DEFAULT NULL');
  }
}
export function read(db: DatabaseSync): Row {
  const row = db.prepare('SELECT id, name, email, nickname, secretNote FROM profile WHERE id = 1').get();
  if (!row || typeof row.id !== 'number' || typeof row.name !== 'string' || typeof row.email !== 'string'
      || !(row.nickname === null || typeof row.nickname === 'string')
      || !(row.secretNote === null || typeof row.secretNote === 'string')) throw new Error('invalid storage');
  return { id: row.id, name: row.name, email: row.email, nickname: row.nickname, secretNote: row.secretNote };
}
