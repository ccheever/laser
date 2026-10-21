/** Values are physical SQLite record fields, not a SELECT projection. */
export type Cell =
  | { kind: 'null' }
  | { kind: 'integer'; value: string }
  | { kind: 'real'; value: number }
  | { kind: 'text'; value: string }
  | { kind: 'blob'; hex: string };

export interface StoredRow { rowid: string; values: Cell[] }
export interface Table { name: string; rootPage: number; rows: StoredRow[] }
export interface SchemaEntry {
  type: string;
  name: string;
  tableName: string;
  rootPage: number;
  sql: string | null;
}
export interface Snapshot {
  ok: true;
  pageSize: number;
  schema: SchemaEntry[];
  tables: Table[];
}
export interface ReadFailure {
  ok: false;
  error: { code: 'invalid' | 'unsupported' | 'limit'; message: string };
}
export type ReadResult = Snapshot | ReadFailure;
export interface Reader { read(bytes: Uint8Array): ReadResult }

type Bindings =
  | { kind: 'bytes'; inspect: (bytes: Uint8Array) => string }
  | { kind: 'hex'; inspect: (hex: string) => string };

function record(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null;
}
function integer(value: unknown): value is string {
  return typeof value === 'string' && /^-?(0|[1-9][0-9]*)$/.test(value);
}
function cell(value: unknown): value is Cell {
  if (!record(value)) return false;
  switch (value.kind) {
    case 'null': return true;
    case 'integer': return integer(value.value);
    case 'real': return typeof value.value === 'number' && Number.isFinite(value.value);
    case 'text': return typeof value.value === 'string';
    case 'blob': return typeof value.hex === 'string' && /^(?:[0-9a-f]{2})*$/.test(value.hex);
    default: return false;
  }
}
function rootPage(value: unknown): value is number {
  return typeof value === 'number' && Number.isSafeInteger(value) && value >= 0;
}
function schema(value: unknown): value is SchemaEntry {
  return record(value) && typeof value.type === 'string' && typeof value.name === 'string'
    && typeof value.tableName === 'string' && rootPage(value.rootPage)
    && (value.sql === null || typeof value.sql === 'string');
}
function row(value: unknown): value is StoredRow {
  return record(value) && integer(value.rowid)
    && Array.isArray(value.values) && value.values.every(cell);
}
function table(value: unknown): value is Table {
  return record(value) && typeof value.name === 'string' && rootPage(value.rootPage)
    && Array.isArray(value.rows) && value.rows.every(row);
}

/** Validate the host boundary instead of trusting generated .d.ts declarations. */
export function decodeResult(json: string): ReadResult {
  const value: unknown = JSON.parse(json);
  if (record(value) && value.ok === false && record(value.error)
    && typeof value.error.code === 'string'
    && ['invalid', 'unsupported', 'limit'].includes(value.error.code)
    && typeof value.error.message === 'string') {
    return { ok: false, error: { code: value.error.code as ReadFailure['error']['code'], message: value.error.message } };
  }
  if (record(value) && value.ok === true && rootPage(value.pageSize)
    && Array.isArray(value.schema) && value.schema.every(schema)
    && Array.isArray(value.tables) && value.tables.every(table)) {
    return { ok: true, pageSize: value.pageSize, schema: value.schema, tables: value.tables };
  }
  throw new TypeError('MoonBit reader returned an invalid host envelope');
}

export function toHex(bytes: Uint8Array): string {
  let hex = '';
  for (const byte of bytes) hex += byte.toString(16).padStart(2, '0');
  return hex;
}

export function createReader(bindings: Bindings): Reader {
  return {
    read(bytes) {
      if (bytes.byteLength > 16 * 1024 * 1024) {
        return { ok: false, error: { code: 'limit', message: 'Input exceeds 16 MiB experiment limit' } };
      }
      return decodeResult(bindings.kind === 'bytes' ? bindings.inspect(bytes) : bindings.inspect(toHex(bytes)));
    },
  };
}

/** This experiment's Wasm string bridge uses JS string builtins. */
export async function loadWasmReader(bytes: BufferSource): Promise<Reader> {
  const { instance } = await WebAssembly.instantiate(bytes, {}, {
    builtins: ['js-string'],
    importedStringConstants: '_',
  });
  // This is the single unchecked native-module boundary; each returned value is validated.
  const inspect = instance.exports.inspect_hex as ((hex: string) => string) | undefined;
  if (typeof inspect !== 'function') throw new TypeError('Wasm module is missing inspect_hex');
  return createReader({ kind: 'hex', inspect });
}
