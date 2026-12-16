# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode361.txt, SHA-256 552694bd612d88b55c76a4fb4145746d90900f59181f8295afee45277d836df1

**Review:** No concrete witness-replay, exposure, bounds, or lifecycle blocker remains. Sized replay (`replay_sized` with LSRI spec hash), prefix-only exports, overflow-free `@span`/`@apart` checks (capped at `INT32_MAX`, guaranteeing non-null `@exchange` via nonempty `out`), full-width `bool`/`u8` validation, and poison-first lifecycle/refusal handling all hold. (Minor: `fs::rename(staged, out)` may fail cross-filesystem.)

**Challenging Rust comparisons:** The Node comparison is asymmetric: Rust omits poison and multi-slot liveness checks and uses a different allocator, inflating K's +6.54% per-row gap. More importantly, the +11.54% batch gap outlives wrapper overhead—pointing to inner-loop codegen, missing `noalias`, or layout differences across only six drains on one engine.

**Speed ideas preserving guarantees:**
1. Emit `@method{j}` as `static` so Clang inlines it into `$call_*`, eliminating duplicate poison checks and call overhead.
2. Add `restrict` on validated disjoint slices to match Rust's `noalias` optimization.
3. Return small scalars (`bool`, `u32`) without `out` validation or memory writes via a non-BigInt status/value convention.
4. Check interior allocator holes before `laserrt_append` grows pages.
