import { font_cut, type FontSpan, type CutDecision } from "./kernel";

export function inspect(text: Uint8Array, span: FontSpan): CutDecision {
  return font_cut(text, span);
}

export function main(text: Uint8Array, first: number, stop: number, boundary: number): number {
  const answer = inspect(text, { first, stop, boundary });
  if (!answer.range_ok) return 1;
  return answer.boundary_ok ? 0 : 2;
}
