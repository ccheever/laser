// Generated from tables/actor_v2.toml (P15). Edit the table, never this file.
export const VERSION = 2;
export const MAX_PAYLOAD = 16777216;
export const MAX_TEXT = 4096;
export const MAX_ALLOC_BYTES = 16777216;
export const MAX_ITEMS = 67108864;
export const MAX_DEPTH = 64;
const encoder = new TextEncoder();
const decoder = new TextDecoder('utf-8', { fatal: true });
export const DEFAULT_BUDGET = Object.freeze({
maxBytes: MAX_PAYLOAD,
maxText: MAX_TEXT,
maxAllocBytes: MAX_ALLOC_BYTES,
maxItems: MAX_ITEMS,
maxDepth: MAX_DEPTH,
});

class Reader {
constructor(bytes) {
this.bytes = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes);
this.view = new DataView(this.bytes.buffer, this.bytes.byteOffset, this.bytes.byteLength);
this.pos = 0;
}
remaining() { return this.bytes.length - this.pos; }
take(n) {
if (n < 0 || this.pos + n > this.bytes.length) throw new Error('truncated');
const s = this.bytes.subarray(this.pos, this.pos + n);
this.pos += n;
return s;
}
readU8() { const v = this.view.getUint8(this.pos); this.pos += 1; return v; }
readBool() {
if (this.remaining() < 1) throw new Error('truncated');
const v = this.readU8();
if (v === 0) return false;
if (v === 1) return true;
throw new Error(`invalid_bool:${v}`);
}
readU16() { if (this.remaining() < 2) throw new Error('truncated'); const v = this.view.getUint16(this.pos, true); this.pos += 2; return v; }
readU32() { if (this.remaining() < 4) throw new Error('truncated'); const v = this.view.getUint32(this.pos, true); this.pos += 4; return v; }
readU64() { if (this.remaining() < 8) throw new Error('truncated'); const v = this.view.getBigUint64(this.pos, true); this.pos += 8; return v; }
readText(budget) {
const len = this.readU32();
if (len > budget.maxText) throw new Error('budget:max_text');
const cap = Math.min(budget.maxAllocBytes, this.remaining() * 64);
if (len > cap) throw new Error('budget:max_alloc_bytes');
return decoder.decode(this.take(len));
}
readBytes(budget) {
const len = this.readU32();
if (len > budget.maxBytes) throw new Error('budget:max_bytes');
const cap = Math.min(budget.maxAllocBytes, this.remaining() * 64);
if (len > cap) throw new Error('budget:max_alloc_bytes');
return new Uint8Array(this.take(len));
}
finish() { if (this.remaining() !== 0) throw new Error(`trailing_bytes:${this.remaining()}`); }
}

export const DeliveryVerdictTag = Object.freeze({"Accepted":0,"DroppedOwnerEnded":3,"DuplicateDropped":1,"HeldPaused":2});
export const EffectClassTag = Object.freeze({"ReadOnly":0,"RelaxedWrite":1,"StrictDurable":2});
export const OwnerLife = Object.freeze({"Active":0,"HiddenKept":1,"HiddenPaused":2,"Inactive":3,"Retired":4});
export const StrictStateTag = Object.freeze({"AcceptedIntent":0,"ExternalAuthorized":2,"RevertedDefiniteRefusal":3,"Settled":6,"StrictCommitted":1,"UnknownExternalAttempt":5,"UnknownStoreCommit":4});

export function encodeEnvelope(env) {
  let size = 0;
  size += 2;
  size += 8;
  size += 8;
  size += 8;
  size += 8;
  size += 8;
  size += 4;
  const _t7 = encoder.encode(env.ordering_key);
  if (_t7.length > MAX_TEXT) throw new Error('budget:max_text');
  size += 4 + _t7.length;
  const _b8 = env.payload instanceof Uint8Array ? env.payload : new Uint8Array(env.payload);
  if (_b8.length > MAX_PAYLOAD) throw new Error('budget:max_bytes');
  size += 4 + _b8.length;
  const out = new Uint8Array(size);
const view = new DataView(out.buffer);
let off = 0;
  view.setUint16(off, env.version, true); off += 2;
  view.setBigUint64(off, BigInt(env.correlation), true); off += 8;
  view.setBigUint64(off, BigInt(env.grant_id), true); off += 8;
  view.setBigUint64(off, BigInt(env.stream_id), true); off += 8;
  view.setBigUint64(off, BigInt(env.seq), true); off += 8;
  view.setBigUint64(off, BigInt(env.account_partition_epoch), true); off += 8;
  view.setUint32(off, env.shape_id, true); off += 4;
  view.setUint32(off, _t7.length, true); off += 4;
  out.set(_t7, off); off += _t7.length;
  view.setUint32(off, _b8.length, true); off += 4;
  out.set(_b8, off); off += _b8.length;
  return out;
}
export function decodeEnvelope(bytes, budget = DEFAULT_BUDGET) {
  const r = new Reader(bytes);
  const version = r.readU16();
  if (version !== VERSION) throw new Error(`version_disagreement:${VERSION}:${version}`);
  const correlation = r.readU64();
  const grant_id = r.readU64();
  const stream_id = r.readU64();
  const seq = r.readU64();
  const account_partition_epoch = r.readU64();
  const shape_id = r.readU32();
  const ordering_key = r.readText(budget);
  const payload = r.readBytes(budget);
  r.finish();
  return { version, correlation, grant_id, stream_id, seq, account_partition_epoch, shape_id, ordering_key, payload };
}

export const MESSAGE_IDS = Object.freeze({"Ack":5,"GrantCredit":2,"Prepare":4,"RetireCarrier":3,"StatelessCall":6,"StatelessReply":7,"StreamDeltaMsg":1});
export function encodeMessage(kind, body) {
  let size = 3;
  if (kind === "Ack") {
  size += 8;
  size += 8;
  size += 1;
  const _t3 = encoder.encode(body.detail);
  if (_t3.length > MAX_TEXT) throw new Error('budget:max_text');
  size += 4 + _t3.length;
    const out = new Uint8Array(size);
const view = new DataView(out.buffer);
let off = 0;
view.setUint16(off, VERSION, true); off += 2;
view.setUint8(off, 5); off += 1;
  view.setBigUint64(off, BigInt(body.op_id), true); off += 8;
  view.setBigUint64(off, BigInt(body.attempt_id), true); off += 8;
  view.setUint8(off, body.ok ? 1 : 0); off += 1;
  view.setUint32(off, _t3.length, true); off += 4;
  out.set(_t3, off); off += _t3.length;
    return out;
  }
  if (kind === "GrantCredit") {
  size += 8;
  size += 4;
  size += 4;
    const out = new Uint8Array(size);
const view = new DataView(out.buffer);
let off = 0;
view.setUint16(off, VERSION, true); off += 2;
view.setUint8(off, 2); off += 1;
  view.setBigUint64(off, BigInt(body.stream_id), true); off += 8;
  view.setUint32(off, body.add_items, true); off += 4;
  view.setUint32(off, body.add_bytes, true); off += 4;
    return out;
  }
  if (kind === "Prepare") {
  size += 8;
  size += 8;
  const _t2 = encoder.encode(body.idempotency_key);
  if (_t2.length > MAX_TEXT) throw new Error('budget:max_text');
  size += 4 + _t2.length;
    const out = new Uint8Array(size);
const view = new DataView(out.buffer);
let off = 0;
view.setUint16(off, VERSION, true); off += 2;
view.setUint8(off, 4); off += 1;
  view.setBigUint64(off, BigInt(body.op_id), true); off += 8;
  view.setBigUint64(off, BigInt(body.attempt_id), true); off += 8;
  view.setUint32(off, _t2.length, true); off += 4;
  out.set(_t2, off); off += _t2.length;
    return out;
  }
  if (kind === "RetireCarrier") {
  size += 8;
    const out = new Uint8Array(size);
const view = new DataView(out.buffer);
let off = 0;
view.setUint16(off, VERSION, true); off += 2;
view.setUint8(off, 3); off += 1;
  view.setBigUint64(off, BigInt(body.carrier_generation), true); off += 8;
    return out;
  }
  if (kind === "StatelessCall") {
  size += 8;
  size += 8;
  const _t2 = encoder.encode(body.export_name);
  if (_t2.length > MAX_TEXT) throw new Error('budget:max_text');
  size += 4 + _t2.length;
  const _b3 = body.args_bytes instanceof Uint8Array ? body.args_bytes : new Uint8Array(body.args_bytes);
  if (_b3.length > MAX_PAYLOAD) throw new Error('budget:max_bytes');
  size += 4 + _b3.length;
    const out = new Uint8Array(size);
const view = new DataView(out.buffer);
let off = 0;
view.setUint16(off, VERSION, true); off += 2;
view.setUint8(off, 6); off += 1;
  view.setBigUint64(off, BigInt(body.correlation), true); off += 8;
  view.setBigUint64(off, BigInt(body.grant_id), true); off += 8;
  view.setUint32(off, _t2.length, true); off += 4;
  out.set(_t2, off); off += _t2.length;
  view.setUint32(off, _b3.length, true); off += 4;
  out.set(_b3, off); off += _b3.length;
    return out;
  }
  if (kind === "StatelessReply") {
  size += 8;
  size += 1;
  const _b2 = body.value_bytes instanceof Uint8Array ? body.value_bytes : new Uint8Array(body.value_bytes);
  if (_b2.length > MAX_PAYLOAD) throw new Error('budget:max_bytes');
  size += 4 + _b2.length;
  const _t3 = encoder.encode(body.error_text);
  if (_t3.length > MAX_TEXT) throw new Error('budget:max_text');
  size += 4 + _t3.length;
    const out = new Uint8Array(size);
const view = new DataView(out.buffer);
let off = 0;
view.setUint16(off, VERSION, true); off += 2;
view.setUint8(off, 7); off += 1;
  view.setBigUint64(off, BigInt(body.correlation), true); off += 8;
  view.setUint8(off, body.ok ? 1 : 0); off += 1;
  view.setUint32(off, _b2.length, true); off += 4;
  out.set(_b2, off); off += _b2.length;
  view.setUint32(off, _t3.length, true); off += 4;
  out.set(_t3, off); off += _t3.length;
    return out;
  }
  if (kind === "StreamDeltaMsg") {
  size += 8;
  const _t1 = encoder.encode(body.ordering_key);
  if (_t1.length > MAX_TEXT) throw new Error('budget:max_text');
  size += 4 + _t1.length;
  size += 4;
  size += 8;
  const _b4 = body.payload instanceof Uint8Array ? body.payload : new Uint8Array(body.payload);
  if (_b4.length > MAX_PAYLOAD) throw new Error('budget:max_bytes');
  size += 4 + _b4.length;
    const out = new Uint8Array(size);
const view = new DataView(out.buffer);
let off = 0;
view.setUint16(off, VERSION, true); off += 2;
view.setUint8(off, 1); off += 1;
  view.setBigUint64(off, BigInt(body.seq), true); off += 8;
  view.setUint32(off, _t1.length, true); off += 4;
  out.set(_t1, off); off += _t1.length;
  view.setUint32(off, body.shape_id, true); off += 4;
  view.setBigUint64(off, BigInt(body.account_partition_epoch), true); off += 8;
  view.setUint32(off, _b4.length, true); off += 4;
  out.set(_b4, off); off += _b4.length;
    return out;
  }
  throw new Error(`unknown_message:${kind}`);
}
export function decodeMessage(bytes, budget = DEFAULT_BUDGET) {
const r = new Reader(bytes);
const version = r.readU16();
if (version !== VERSION) throw new Error(`version_disagreement:${VERSION}:${version}`);
const id = r.readU8();
  if (id === 5) {
  const op_id = r.readU64();
  const attempt_id = r.readU64();
  const ok = r.readBool();
  const detail = r.readText(budget);
    r.finish();
    return { kind: "Ack", body: { op_id, attempt_id, ok, detail } };
  }
  if (id === 2) {
  const stream_id = r.readU64();
  const add_items = r.readU32();
  const add_bytes = r.readU32();
    r.finish();
    return { kind: "GrantCredit", body: { stream_id, add_items, add_bytes } };
  }
  if (id === 4) {
  const op_id = r.readU64();
  const attempt_id = r.readU64();
  const idempotency_key = r.readText(budget);
    r.finish();
    return { kind: "Prepare", body: { op_id, attempt_id, idempotency_key } };
  }
  if (id === 3) {
  const carrier_generation = r.readU64();
    r.finish();
    return { kind: "RetireCarrier", body: { carrier_generation } };
  }
  if (id === 6) {
  const correlation = r.readU64();
  const grant_id = r.readU64();
  const export_name = r.readText(budget);
  const args_bytes = r.readBytes(budget);
    r.finish();
    return { kind: "StatelessCall", body: { correlation, grant_id, export_name, args_bytes } };
  }
  if (id === 7) {
  const correlation = r.readU64();
  const ok = r.readBool();
  const value_bytes = r.readBytes(budget);
  const error_text = r.readText(budget);
    r.finish();
    return { kind: "StatelessReply", body: { correlation, ok, value_bytes, error_text } };
  }
  if (id === 1) {
  const seq = r.readU64();
  const ordering_key = r.readText(budget);
  const shape_id = r.readU32();
  const account_partition_epoch = r.readU64();
  const payload = r.readBytes(budget);
    r.finish();
    return { kind: "StreamDeltaMsg", body: { seq, ordering_key, shape_id, account_partition_epoch, payload } };
  }
  throw new Error(`unknown_message:${id}`);
}
