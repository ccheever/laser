import { cache_policy, type CacheEdges, type CacheAction } from "./kernel";

export function decide(edges: CacheEdges): CacheAction {
  return cache_policy(edges);
}

export function main(word: number): number {
  const action = decide({
    left_safe: (word & 1) !== 0,
    right_safe: (word & 2) !== 0,
    join_start: (word & 4) !== 0,
    join_end: (word & 8) !== 0,
    whole_run: (word & 16) !== 0,
    hyphen: (word & 32) !== 0,
  });
  return (action.reuse ? 1 : 0) + (action.extend_start ? 2 : 0)
    + (action.extend_end ? 4 : 0) + (action.virtual_start ? 8 : 0)
    + (action.virtual_end ? 16 : 0);
}
