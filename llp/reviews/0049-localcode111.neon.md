# LLP 0049.004, Place ordinary K locals — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/localcode111.txt, SHA-256 37eef062bac45499af85af7edd283e53e375c7a218d624e09f53062f8477aa4d

**Verdict:** No blockers to keeping this as an opt-in, test-only projection with no production authority or speed claim. The fail-closed boundary (`value_input()?`, `dedicated()`, `--exact-body --caller` enforcement, and `proved:false`/`selectable:false`) prevents silent promotion.

**Code Review**
- **Silent miscompilation:** None found in the supported subset; unsupported statements, non-`u64` ops, and multi-advance loops fail closed. Two defensive gaps remain:
  1. `Project::new` maps every non-temp `u64` local to `x.{name}` without checking for duplicate names among *unpinned* locals (`choices` only checks pinned ones). If `Region::parse` ever allowed duplicate `place` declarations, shadowed locals would silently alias; reject duplicate names in `Project::new`.
  2. `Project::new` binds extra `u64` params without verifying `ParamMode::In` (relying on downstream checks).
- **Source identity / overclaim:** Clean separation: `place_locals` emits typed `.lsrm`, re-parses it, and quotes IR separately from numeric words. However, `linked.rs` only Lean-proves and natively replays `auto`, `(x9,x12)`, and `(x12,x9)`—none collide with default registers (`x0,x3,x4,x5`). Collision relocation is checked at query/interpreter level (240 pairs), not yet through linked replay or Lean.
- **Operand aliasing:** Sound. `self.bank` permanently reserves cursor, count, result, and all non-temp `u64` locals; `operand()` threads `&mut bank` so nested RHS/helper arguments never clobber live operands or `dst`. (Register copy emits `mov #0; add` instead of `mov`, costing one extra instruction and scratch register, safe because exhaustion fails closed.)
- **Path & count correctness:** Sound for `k = 0` and `k >= 1`. All `k` length checks precede any seed load; `lsr w{r}, w{r}, #0` clears upper bits before `cbz`/`subs`.
- **Register hard demands:** `dedicated()` enforces that every read/write of a pinned register carries its tag and has both producer and consumer; `matches_words` independently checks exact numeric words across all 240 pairs.
- **CLI regressions:** None. `--place-arm64=` is confined to `query region` and `test-region`, and `test-region` requires `--exact-body --caller`.

**Challenging Rust Comparisons & How K Could Beat Rust**
`oracle.rs` is a two-pass correctness oracle, not a tuned Rust baseline. Against idiomatic `-O` Rust (`iter_mut`), this scalar lowering loses on auto-vectorization, unrolling, and copy overhead (`mov #0; add`), while requiring per-program Lean proofs. To beat shipping Rust with equal guarantees, K should leverage: (1) verified whole-region register pinning and custom call boundaries that eliminate AAPCS64 spills; (2) proof-discharged bounds/aliasing elimination where LLVM's SCEV inserts runtime checks or fails to vectorize; and (3) a verified lowering pass emitting NEON/unrolled schedules rather than hand-proving scalar loops.
