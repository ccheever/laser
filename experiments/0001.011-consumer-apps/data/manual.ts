import type { DatabaseSync } from 'node:sqlite';
import { decode, formJson, object } from './contracts.ts';
import type { Form, Result, Service, Trace } from './contracts.ts';
import { migrate, read } from './storage.ts';
import type { Row } from './storage.ts';
export type Command = { name?: string; nickname?: string | null };
declare const validated: unique symbol;
export type ValidatedCommand = Command & { readonly [validated]: true };
export type PublicProfile = { id: number; name: string; nickname: string | null };
export function validate(raw: Record<string, unknown>): Result<ValidatedCommand> {
  for (const key of Object.keys(raw)) {
    if (key === 'id' || key === 'email' || key === 'secretNote') return { ok: false, error: 'forbidden' };
    if (key !== 'name' && key !== 'nickname') return { ok: false, error: 'unknown' };
  }
  const command: Command = {};
  if (Object.hasOwn(raw, 'name')) {
    if (typeof raw.name !== 'string' || raw.name.length === 0 || raw.name.length > 80) return { ok: false, error: 'invalid' };
    command.name = raw.name;
  }
  if (Object.hasOwn(raw, 'nickname')) {
    if (raw.nickname !== null && (typeof raw.nickname !== 'string' || raw.nickname.length > 40)) return { ok: false, error: 'invalid' };
    command.nickname = raw.nickname;
  }
  // The brand can be constructed only at the authoritative validation boundary.
  return { ok: true, value: command as ValidatedCommand };
}
function persist(db: DatabaseSync, command: ValidatedCommand): void {
  const old = read(db);
  db.prepare('UPDATE profile SET name = ?, nickname = ? WHERE id = 1').run(
    command.name === undefined ? old.name : command.name,
    command.nickname === undefined ? old.nickname : command.nickname,
  );
}
function publicProfile(row: Row): PublicProfile {
  return { id: row.id, name: row.name, nickname: row.nickname };
}
function decodePublic(wire: string): PublicProfile {
  const raw: unknown = JSON.parse(wire);
  if (!object(raw) || typeof raw.id !== 'number' || typeof raw.name !== 'string'
      || !(raw.nickname === null || typeof raw.nickname === 'string')) throw new Error('bad public response');
  return { id: raw.id, name: raw.name, nickname: raw.nickname };
}
export function create(db: DatabaseSync): Service<PublicProfile> {
  migrate(db);
  function request(json: string): Trace<PublicProfile> {
    const decoded = decode(json);
    if (!decoded.ok) return { result: decoded };
    const command = validate(decoded.value);
    if (!command.ok) return { result: command };
    persist(db, command.value);
    const wire = JSON.stringify(publicProfile(read(db)));
    return { wire, result: { ok: true, value: decodePublic(wire) } };
  }
  return { request, submit(form: Form) { return request(formJson(form)); } };
}
