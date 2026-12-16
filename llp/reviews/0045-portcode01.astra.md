# LLP 0045, Ibex3 in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/portcode01.txt, SHA-256 69da0e5215d86f148ff92859c1bccd8c8fadb5e2782d42cce3891667741e4209

**High — Mixed comparisons can bypass rejection.** `predicates::expand` treats every `not` as a fresh comparison boundary. For example,

```k
fn test(ok:bool, i,n:u32)->bool:
  return ok == not 0 < i < n
```

Expansion hides the second comparison inside parentheses before `expr` checks for chains. The same happens with `ok == not i in (1,2)`. Validate the enclosing comparison before expansion. Require explicit parentheses for nested boolean comparisons and add rejection tests for both forms.

**Medium — Guard and edit equivalence remains untested.** The added tests compare lowered text for reads. Exercise nested calls with indexed edits, including a missing `edit` marker and an out-of-bounds index behind a false predicate. Compare checked IR, mutation counts and diagnostics against handwritten predicates at the guard limit and immediately beyond it.

**Medium — Chunk source mapping lacks direct coverage.** `lower_lines` skips consumed rows before `map.finish_row`. The test checks the declaration and a subsequent function, leaving chunk mappings unverified. Assert physical chunk lines, parent relationships and declaration attribution across CRLF, comments, row insertion and single-byte edits in both mapped lowering paths.

**Performance evidence is missing.** Compare equivalent optimized Rust `match` and range predicates alongside shipping Rust on identical dispatch distributions. Include integrated timings, uncertainty, code size and ROM costs. For dense literal membership, test a range-guarded bit mask after type checking. For unsigned intervals, investigate a proven wrapping-subtraction comparison. Preserve short circuits, checked accesses and floating-point semantics. Inspect optimized Rust output first, since it may already perform both transformations.
