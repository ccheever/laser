# LLP 0049.001, Split loans — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/splitcode107.txt, SHA-256 b4d11756baca1b2d17ed15e2a91a5faad6e4a4f156426b2edfb043d0dd089bf6

### Code Review: K Checked Slice Ownership

**Assessment:** The local sibling rule in `laws.rs` is sound under current K invariants. Requiring `loans.k && !*unchecked`, `view.is_some()` on both locks, and matching `Cut::Literal`/`Cut::Local` prevents overlapping prefixes/suffixes, keeps ancestors (`s` and its owner) locked, and rejects a third conflicting sibling. Keeping raw IR conservative (`loans.k == false`) and preserving `part` across temp-to-`let` transfer in `IrStmt::Let` are clean.

**Hidden interactions & gaps:**
1. **`Cut::stable` trusts `is_mut` without write verification:** Disjointness depends on `!local.is_mut && !local.is_temp && !local.is_project && local.mode == ParamMode::In` implying immutability. If any lowering pass emits `IrStmt::Assign` to a `!is_mut` slot or reuses a `LocalId`, aliasing will be silently accepted. Add an IR invariant check asserting no `Assign` targets a `!is_mut` local.
2. **Loop counters:** `test_loop` hides a usability gap with `let k = i` because loop indices fail `Cut::stable` when marked mutable. Loop lifetimes themselves remain safe because `check_stmts` truncates body locks at iteration end.
3. **Diagnostic hint over-trigger:** `Part::opposite` fires on distinct literals (`1` vs `2`), emitting a slightly misleading `"bind the cut once"` hint.

**Missing concrete tests:**
- *Chained unnamed parent release:* `let p = s.tail_mut(k).take_mut(1); let l = s.take_mut(k);` with `p` ending before `l`—verifies `release_chain` drops the unnamed `tail_mut` lock without leaking `s`'s lock or releasing `l`.
- *Symmetric mixed mutability:* `let l = s.take_mut(k); let r = s.tail(k); let c = r;` (`splits.rs` only tests `take` + `tail_mut`).
- *Pilot empty-half writeback:* Execute `reverse(s, 0)` and `reverse(s, s.len)` under `PilotState` (not only the C host) to exercise `len == 0` in `writeback`.
- *`out` parameter cut* (if supported) to confirm `ParamMode::In` rejects it.

### Challenging Rust Comparisons & Beating Rust

Comparing hand-authored `machine arm64 pair_edit` against non-inlined Rust is apples-to-oranges: shipping Rust (`rustc -O`/LTO, free to inline `split_at_mut`) gets LLVM `noalias`, drops inner bounds checks via `..n` clamping/`zip`, and avoids the machine listing's extra `ldr x5, [x0]` read when `right` is shorter. Conversely, ordinary K currently retains per-access bounds checks and withholds alias facts, so shipping Rust will outperform it. Benchmark `ibex3`'s `joined` end-to-end against idiomatic Rust (`split_at_mut` + clamping, same target CPU), not isolated `paired` calls.

**How K can beat shipping Rust with identical guarantees:**
1. Emit backend `noalias` from K's proven Law-1/split disjointness.
2. Add verified loop-range bounds-check elimination (`0..<min(l.len, r.len)`).
3. Exploit K's private calling conventions, `no_gc`/`no_alloc` contracts, and compact trap-only ABI (no unwind/panic-formatting bloat) to win on register pressure, code size, and icache in real solvers.
