// Minimal runtime surface used here; no third-party node types or broad escape types.
declare module 'node:sqlite' {
  type Value = string | number | bigint | null | Uint8Array;
  export class DatabaseSync {
    constructor(path: string);
    exec(sql: string): void;
    prepare(sql: string): {
      get(...values: Value[]): Record<string, Value> | undefined;
      run(...values: Value[]): { changes: number | bigint; lastInsertRowid: number | bigint };
    };
    close(): void;
  }
}
