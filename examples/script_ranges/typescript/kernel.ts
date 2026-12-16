export interface TextRange { start: number; end: number }
export type Hit = { index: number; found: boolean };
export function find_byte(data: Uint8Array, window: TextRange, needle: number): Hit {
  if (window.end <= data.length) {
    for (let i = window.start; i < window.end; i++) {
      if (data[i] === needle) return { index: i, found: true };
    }
  }
  return { index: 0, found: false };
}
