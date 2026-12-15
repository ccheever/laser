# LLP 0038, Mixed paragraph output — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-ParagraphOutput.j9RjSz/panel/publish.txt, SHA-256 98753c37d1fd566e9b44b9a12eb883f1491b83cad1b39438f648ec195104535d

**Recommendation: Revise** (hold adoption; keep Rust shipping). Correctness, Lean certification, and `Plan::Bytes` are sound, but the K kernels miss performance parity against `aligned` Rust and regress on short inputs. Revise the ABI/kernels, research framing, and tests before running the 18-pair, two-link-order decision benchmark.

**Correctness, Accounting, and Failure Semantics**
Bytes, class identity, and X9 removal are sound. `Plan::Bytes` packs 5-bit original class, 2-bit `len_utf8 - 1`, and 1-bit eligibility; `publish_mixed` encodes visible levels (`128` for `LRE/RLE/LRO/RLO/PDF/BN`, since implicit levels are `<= 126`) and 13-bit relative ends (`<= 1024`) into `u32` rows, advancing `self.byte` with `checked_add` only through the last checkpoint. Interleaved charging preserves total charges (`n + count`), polls, and remaining credit (`suspend.sh` verifies boundary totals, not per-poll work). However, `room / 2` causes Zeno halving (`127, 63, 31…`) near scheduled poll boundaries, multiplying FFI calls. Private `Output` state never escapes cancellation, no loan crosses `.await`, and release failures (`Published(0, 0)`, mismatches) panic cleanly via host assertions.

**Challenging Rust and Memory Comparisons**
`research.md` understates the deficit as “less consistent”: K loses to `aligned` Rust on 11/12 `section` (+6% to +38%) and all 12 `levels` (+6% to +34%) inputs, and regresses +33% to +58% on `short` vs `ship`/`prior`. Gains over `ship`/`prior` come from batching and `Plan::Bytes`, not K—and `aligned` is itself handicapped by the same copy/pack/unpack ABI. The 15-byte/scalar saving vs `prior` is purely `Plan::Bytes` (`k` vs `aligned` is Δ0), vanishes in `prepare`/`full` peak heap (Δ0), and omits the 1992B vs 1056B `ship` future size. Moreover, `section`/`levels` exclude plan construction, and the five-pair survey has high `repeat` noise.

**Beating Optimized Rust Safely**
- Eliminate per-call zeroing of 1.5 KiB stack scratch (`scratch`, `codes`, `rows`) and the `classes()` `C`-to-`u8` copy.
- Write `levels: Slice[u8]` directly and compact checkpoints into a separate `0..points` slice, avoiding per-scalar host unpacking.
- Propagate pre-loop length equalities and bitmask bounds in verification to drop redundant in-loop guards (`i >= *.len`, `extra > 3`, `span > 1020`, `points >= 256`) that block vectorization.
- Eliminate scheduled `room / 2` halving.

**Ergonomics, Syntax, and Test Gaps**
No syntax change is needed, but Lean proof friction forces noisy guards and triplicated bit-packing across Rust and K. Test gaps: no negative tests for K rejection paths (`c > BC_WS`, `level > 126`, `base > 1`, bad lengths, eligibility on non-strong classes); `output_every_class_and_level` never tests `point = true` round-trips; `Plan::Wide` lacks cancellation and `usize::MAX` tests; and no static check binds `C as u8` to `left::CLASSES` and `BC_*`.
