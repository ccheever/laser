# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/highideas93.txt, SHA-256 b2f32628353ef19fa7bce7bf62e4f5dd0e41b17424f191c056c6f462731d5acf

## Research corrections

`ALL` is unambiguous in `solve` because `limit==ALL` is rejected. The decoder’s valid all-ones target is a separate problem. Also, `cache_use` synthesizes status 5 despite the comment assigning all errors to the decoder.

The generated wrapper mismatch demonstrates a maintenance hazard. It establishes no observed execution bug.

## Proposals

**1. Allow indexed membership.** Write `if pc<code.len and code[pc] in (1,2,3):`. Bind the receiver once on the guarded branch, then compare against each alternative in order. Retain the current alternative restrictions initially. Reject incompatible alternatives. Test an empty slice and a receiver that increments a counter. Withdraw if lowering cannot preserve conditional evaluation and existing proof visibility.

**2. Give offsets nominal units.** Declare `distinct GraphWord(u32)` and `distinct RowIndex(u32)`. Define `row(i:GraphWord) -> RowIndex` with `requires (i.raw&3)==0`, returning `RowIndex(i.raw>>2)`. Allow slices to declare their index unit. Erase wrappers after type checking, retaining conversion obligations and ordinary bounds checks. Reject `incoming[a]` for compact storage and conversion of an unaligned successor. Withdraw if real callers routinely circumvent units through `.raw`.

**3. Make fixed-width reads ordinary values.** Write `let [a,b,start,end]=graph.read[4](i)`. Lower to four ordered scalar reads into immutable locals, ending the read loan before subsequent edits. Reuse proven bounds to eliminate checks. Reject arity mismatches and reads conflicting with live exclusive loans. Test self-successors and truncated tails. Withdraw if materialization or extended loans survive lowering.

**4. Charge partitioned traversal once.** Write `partition spans over edges stride 2`, with spans derived from validated row endpoints. Require a contiguous, ordered, exhaustive partition. Derive the inner traversal bound from `edges.len>>1` per pass instead of multiplying every row by every edge. Reject gaps, overlap, odd endpoints and invalidated evidence. Withdraw if the actual fuel accounting cannot justify the tighter bound.

## Rust challenge

Corrected integrated K loses 3.4–5.8% to matched Rust and 14.1–19.1% to specialized Rust. Original rebuild gains establish no shipping win. Prioritize eliminating repeated bounds checks and unnecessary cap scans. Give optimized Rust equivalent opportunities. Measure prepared and fully consumed shipping paths separately, retaining validation, fuel, widening, ownership checks, paired uncertainty and memory accounting.
