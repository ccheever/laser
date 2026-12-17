# LLP 0049.012.008, Logical iterations — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/stepsrev129.txt, SHA-256 fb075a5eb107da513c8caf4e8a5b670e190c6026a496a85981bd510fd41bb82f

**Verdict:** Proceed only as a bounded prototype after closing the proof-to-lowering gaps; do not ratify. Moving unrolling and `+count` splitting from Clang’s pragma into K’s emitter is a real improvement, but this is not yet a general mechanism (one top-level forward loop, wrapping addition only, CLI-scoped). **Keep Rust in production.**

**Unsound cases & Proof boundary:** `Schedule.lean` proves trace equivalence for a fixed `groups` count running the unchanged `step`, not C’s dynamic trip count, hoisted group guard, or split accumulators. Unsoundness remains if `width*step` or `i+width*step` overflows `u32` differently from per-step `plus`/`minus`, if `end` or cursor changes indirectly, or if `+%` lacks exact-bitwidth associativity/commutativity/zero-identity proofs. C lowering of copies, remainder, and recombination stays trusted.

**Object boundary:** Checking ordered packet copies and tail shape still misses dataflow, accumulator independence, and register reuse. Pinned `x0,q0,q1,v2` in `joined` serialize all four SIMD copies and force address rematerialization even with split `cinc`.

**Author boundary:** `--unroll-loop read.tally=4+count` detaches schedules from K source via fragile CLI strings on one secondary entry.

**Comparison & beating Rust:** Shipping Rust scans inlined `ibex_aot` layouts; `widen` gets free registers and 4 accumulators on short vectors (median 30–31 rows), where preheader/tail overhead dominates. Neither proves emitter parity since Ibex3 never calls `tally`. To beat Rust with the same guarantees, accumulate row-emptiness counts in SIMD registers across chunks (combining 0049.012’s vector-carry with 0049.012.007’s zero-observation) and flush once per vector, removing per-row `uaddlv`/`umov`/`cmp`/`cinc` stalls.

**Changes:**
1. Emit the actual grouped/split loop in Lean; prove dynamic trip-count, overflow, and modular-sum projection.
2. Support unpinned/distinct vector registers and check loop-carried dependency depth in objects.
3. Benchmark `{1,4}` lanes × `{1,4}` accumulators in both languages, bucketed by length, plus matched-schedule Rust.
