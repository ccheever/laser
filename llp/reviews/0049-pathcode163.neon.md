# LLP 0049.019.004, Block facts — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/pathcode163.txt, SHA-256 99c542177b6a374d4e7dadd2850676eafebf070a0bc77c7fe52a86e80bc88d88

**Correctness & Stops (`Path`):** `sound` validly derives `Edit.Runs` from `wp`; `entered=false` blocks zero-step cut stops, and fuel exhaustion, decode failure, or `next=none` yield `False`. However, `wp` only proves partial reachability—a self-loop cut passes (`Negative.lean`), leaving termination entirely to the author's rank induction (`drain`). Default `ws.length` fuel in `derive` also rejects valid acyclic paths longer than the image.

**Generality (`ClearMachine`, `Clamp`):** Schedule independence is narrow. `ClearMachine` relies on `exactlyOne` heuristics (`backwardTests`, `returns`, single GPR `>1`, single SIMD, single `subs32 1 1 n`). Any schedule with multiple returns, two scratch/SIMD registers, a scalar tail loop, or `sub`+`cbnz` breaks it. `Clamp` only exercises straight-line `cuts=[]`, not loop-carried reuse.

**Trust & Negative Tests:** Trust rests on `ArmBlock`'s partial sequential model (no SP, alignment traps, or concurrency), `decide +kernel`, and `Image.lean` linkage. Negative tests miss: `Clamp` regressions (e.g., flipped `ls`/`lo`), non-unique `subs32`/register layouts, and a lost-exit/non-decreasing-rank schedule in `ClearMachine`. Asserting `"unsolved goals"` in `clear.rs` is brittle.

**Performance & Rust Comparison:**
- *Proof time (0.6s→3s):* `run_path` invokes `simp [*]` over expanded `wp` terms. Replace with targeted `dsimp`/reflection lemmas to cut overhead.
- *Runtime:* `local_clear` avoids `dup`'s dependency via `movi v0.16b, #0`. Preserving `Edit.Agrees` exact u32 write-order, `clear.lsrm` can match tuned Rust/inline-asm by using `movi` (or `stp xzr,xzr`), widening unrolling, and modeling post-index `stp` writeback in `ArmBlock`—without `dc zva`, which would violate ordered-write proofs.
