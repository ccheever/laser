import type { DatabaseSync } from 'node:sqlite';
import { decode, formJson } from './contracts.ts';
import type { Form, Result, Service, Trace } from './contracts.ts';
import { migrate, read } from './storage.ts';
type Field<T, E extends boolean, P extends boolean> = {
  editable: E; public: P; valid(value: unknown): value is T;
};
function field<T, E extends boolean, P extends boolean>(editable: E, public_: P, valid: (value: unknown) => value is T): Field<T, E, P> {
  return { editable, public: public_, valid };
}
const schema = {
  id: field(false, true, (v): v is number => typeof v === 'number'),
  name: field(true, true, (v): v is string => typeof v === 'string' && v.length > 0 && v.length <= 80),
  email: field(false, false, (v): v is string => typeof v === 'string'),
  nickname: field(true, true, (v): v is string | null => v === null || (typeof v === 'string' && v.length <= 40)),
  secretNote: field(false, false, (v): v is string | null => v === null || typeof v === 'string'),
};
type Schema = typeof schema;
type Value<F> = F extends Field<infer T, boolean, boolean> ? T : never;
type Projection<Flag extends 'editable' | 'public'> = {
  [K in keyof Schema as Schema[K][Flag] extends true ? K : never]: Value<Schema[K]>
};
export type Command = Partial<Projection<'editable'>>;
export type PublicProfile = Projection<'public'>;
declare const validated: unique symbol;
export type ValidatedCommand = Command & { readonly [validated]: true };
function known(key: string): key is keyof Schema { return Object.hasOwn(schema, key); }
export function validate(raw: Record<string, unknown>): Result<ValidatedCommand> {
  const command: Record<string, unknown> = {};
  for (const key of Object.keys(raw)) {
    if (!known(key)) return { ok: false, error: 'unknown' };
    const definition = schema[key];
    if (!definition.editable) return { ok: false, error: 'forbidden' };
    if (!definition.valid(raw[key])) return { ok: false, error: 'invalid' };
    command[key] = raw[key];
  }
  // TS cannot retain the key/value correlation through this runtime schema loop.
  return { ok: true, value: command as ValidatedCommand };
}
function project(raw: Record<string, unknown>): PublicProfile {
  const output: Record<string, unknown> = {};
  for (const key of Object.keys(schema)) {
    if (!known(key)) throw new Error('schema key');
    const definition = schema[key];
    if (!definition.public) continue;
    if (!definition.valid(raw[key])) throw new Error('bad public response');
    output[key] = raw[key];
  }
  return output as PublicProfile;
}
export function create(db: DatabaseSync): Service<PublicProfile> {
  migrate(db);
  function request(json: string): Trace<PublicProfile> {
    const decoded = decode(json);
    if (!decoded.ok) return { result: decoded };
    const command = validate(decoded.value);
    if (!command.ok) return { result: command };
    const old = read(db);
    db.prepare('UPDATE profile SET name = ?, nickname = ? WHERE id = 1').run(
      command.value.name === undefined ? old.name : command.value.name,
      command.value.nickname === undefined ? old.nickname : command.value.nickname,
    );
    const wire = JSON.stringify(project(read(db)));
    const clientDecoded = decode(wire);
    if (!clientDecoded.ok) throw new Error('bad public JSON');
    return { wire, result: { ok: true, value: project(clientDecoded.value) } };
  }
  return { request, submit(form: Form) { return request(formJson(form)); } };
}
