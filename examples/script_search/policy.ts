import { count } from "./counts.lsrk";

// Include the other ASCII case. Nonletters have no alternate spelling.
export function alternate(data: Uint8Array, needle: number): number {
  if (needle >= 65 && needle <= 90) return count(data, needle + 32);
  if (needle >= 97 && needle <= 122) return count(data, needle - 32);
  return 0;
}
