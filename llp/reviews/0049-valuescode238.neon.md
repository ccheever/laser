# LLP 0049.017.013, Checking callers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/valuescode238.txt, SHA-256 9b8be2b2f16af53609775ed96500d1203f4e22537f0bd2f7b8d9ac41d7cdcdd6

**Correctness Blockers: None** within the stated bounded model.
- **Acceptance mode:** `--observe-values` and `observe values` must agree, exclude `--commute-edits`, and isolate symbols (`values_`), reports, and theorems.
- **Stale samples:** `bound`/`usable` enforce `j < n` before substitution; `Row.bind` expands each sample at binding to the current cell or helper expression, proved sound by `interpreted` and `oneStep`.
- **Flags:** `walkMode` threads `Option E` only from `cmp wA,#0` into consecutive `csel` instructions; all other ops, joins, and `BL` reset it to `none`.
- **Framing & mixed BL:** Frameless mode requires `values && procs.isEmpty`. Any retained `proc` enforces `push`/`frame`/`pop`, `2 ≤ pc`, atomic exit, `work.used` reachability, `retained` summary equality by function ID, and `verifiedLeaves`.

**Advice**
- `Storage`/`initialized` documents the host-memory premise clearly, though it is not mechanically linked to physical Arm64 semantics (appropriately listed as trusted).
- Include negative tests with a `dataStep` or branch between `cmp #0` and `csel` to exercise flag clearing.

**Challenging the Rust Comparison**
- `Thin` was ~6× slower than Rust because LLVM auto-vectorizes (NEON) and unrolls. Separating scalar-only Rust is useful for isolating scheduling, but beating a handicapped scalar Rust arm is not a competitiveness win; on 4,096–1M words, scalar K will lose decisively to unrestricted Rust.

**How K Could Beat Rust with the Same Guarantees**
1. **Verified NEON + unrolling:** Extend `Local.Final` to 128-bit vector steps (`ld1`/`st1`, `add.4s`, `bsl`) with a proved scalar tail, matching LLVM’s throughput.
2. **Zero-overhead alias specialization:** Because K’s ABI contract already proves disjointness and alignment at the boundary, K can omit LLVM’s runtime overlap checks and scalar fallbacks—winning on short/mixed lengths (e.g., 257).
3. **Predictable schedules:** Verified `csel` vs. branch schedules avoid LLVM’s heuristic regressions on clustered/dense `repair`.
