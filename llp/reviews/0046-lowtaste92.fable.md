# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/lowtaste92.txt, SHA-256 7e50f85cdeb8584babfeccc07264616a5b69d22774d4d21249802a08500e7796

**Verdict:** the K specifications are pleasant to write. The machine regions in this packet are hand-written code a compiler would likely beat, and nothing here shows K ahead of a matched Rust control.

## Preserve
- The K body as executable spec, `validated links(data:)` as a named fact, `edit` parameters, explicit `+%`.
- Typed operand decoding with no assembler pass-through, and refusals naming the line and required scale (`rows.rs`).
- Candid decision records: the withdrawn loop, the withheld selection, no subtracting ratios across builds.

## Friction and risk, ranked
1. **Guards survive in the hottest loop.**
   - Fact: `solve`'s `handler` runs four checks per edge, while `graph[i]` and `graph[i+1]` targets load unguarded.
   - Fact: K has no matching exit; the machine returns ALL after earlier rows have written `after` and `incoming`.
   - Hypothesis: `valid` covers edges, but credit stops at the second indirection. So the guards are either dead cost or a divergence from K.
2. **Sixteen registers.**
   - Fact: `register()` rejects x16 and above, and `solve` uses all of x0–x15.
   - Fact: `diff` and `bits` spill into `v0` lanes, with a `umov`/`ins` round trip per edge.
   - Fact: each row recomputes `add x10, x0, x9, lsl #2` three times and uses four `ldr` where two `ldp` fit.
   - Hypothesis: this explains part of the deficit against same-representation Rust.
3. **Word-offset indexing defeats native addressing.**
   - Fact: `Access` has no index register, and `add_rows` accepts only the `add` form.
   - Fact: u64 columns at `/4` need `lsl #1`, which A64 register-offset loads cannot encode anyway.
   - Every access costs two instructions, and `lsl #1` before a u64 load reads like a bug.
4. **Contract versus code.** Fact: the LLP says the compiler has no row vocabulary, yet `rows.rs` parses `rows … = wN / 2|4` and checks stability by instruction pattern.

## Everyday problem
`lsr w7, w7, #0` is the required zero-extension spell, exempted by a single pattern match. Likewise `mov #0; sub #1` for −1 and `orr x10, x8, x8` for a move.

## Boundary problem
- Fact: the column-length relation lives in three places with two failure modes. `digest` and `solve` return ALL; `rows` fails binding with "row extent".
- That K branch cannot be compared against the machine.
- Hypothesis: K's early-exit scan versus the machine's full scan also changes fuel.

## Rust comparisons
- Fact: every K win is against wide K or the original Rust rebuild.
- Fact: K loses 3.0–4.0% to both matched Rust pairs and 11.5–13.1% to specialized Rust.
- Fact: the best policy (handler-free compaction) has no Rust pair.
- Fact: shipping `RegSet` holds four u64s and this kernel solves one, so outputs still expand. The 27% memory saving is real but not yet a consumer result.
- A Rust caller invoking the same instructions measures the boundary, not code generation.

## Where K could win (hypotheses)
Safe Rust cannot carry a validated fact across a call without rechecking or `unsafe`; K can. The candidates are:
- zero proven guards in `handler`;
- row-count induction using `ldr [base, idx, lsl #3]`;
- the full register file;
- consumers reading compact columns directly.

## Not verified
`valid`, the Lean obligations and the rest of the Evidence section, which is cut off in the packet.
