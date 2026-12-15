import { main as countLines } from "./app.lsrk";

export function main(data: Uint8Array): number {
  return countLines(data);
}
