// @ref LLP 0001.011#33-one-source-of-truth-with-explicit-views-for-each-boundary — bounded host-language boundary probe.
export type Edited = { state: 'untouched' } | { state: 'editing'; text: string };
export type Form = { name: Edited; nickname: Edited };
export type Failure = { ok: false; error: 'decode' | 'unknown' | 'forbidden' | 'invalid' };
export type Result<T> = { ok: true; value: T } | Failure;
export type Trace<T> = { result: Result<T>; wire?: string };
export interface Service<T> {
  request(json: string): Trace<T>;
  submit(form: Form): Trace<T>;
}
export function object(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}
export function decode(json: string): Result<Record<string, unknown>> {
  let raw: unknown;
  try { raw = JSON.parse(json); } catch { return { ok: false, error: 'decode' }; }
  return object(raw) ? { ok: true, value: raw } : { ok: false, error: 'decode' };
}
export function formJson(form: Form): string {
  const raw: Record<string, string | null> = {};
  if (form.name.state === 'editing') raw.name = form.name.text;
  if (form.nickname.state === 'editing') raw.nickname = form.nickname.text === '' ? null : form.nickname.text;
  return JSON.stringify(raw);
}
