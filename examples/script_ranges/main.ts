import { find_byte, type TextRange, type Hit } from "./kernel";

export function search(data: Uint8Array, window: TextRange, needle: number): Hit {
  return find_byte(data, window, needle);
}

export function main(data: Uint8Array, start: number, end: number, needle: number): number {
  const hit = search(data, { start, end }, needle);
  return hit.found ? hit.index + 1 : 0;
}
