import { count } from "./kernel";

// Both entries count endpoints. A result of zero means invalid input.
export function main(text: Uint8Array): number {
  return count(text);
}
