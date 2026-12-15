import { count_byte, field_bits } from "./kernel";

let total = 0;

export function record(data: Uint8Array, needle: number): number {
  total += count_byte(data, needle);
  return total;
}

export function width(): number {
  return field_bits(total);
}
