# LLP 0049.017.011, moving data across branches, code review — Neon

**Family:** Neon
**Provider/runtime:** Google google/gemini-4-neon via OpenRouter
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results before revisions to the labels, controls and diagnostic report. Split replay pending.
**Input:** Laser-Ibex3.M7rKdG/panel/motion211.txt, SHA-256 d07e995a9c9c1f4e3d4801975cc7591236cf3d402cfdf56709ce953136e54e71

### Soundness
The `Region`/`BlockTree`/`CompareBlocks` transfer design is sound for this scoped experiment: `Refines` uses `walk True` (source) against `walk False` (target) so timeouts cannot discharge obligations; `transfer` inducts on finite source runs (`Edit.Runs`), safely handling back edges; `atReturn` checks every source `RET`; and `UseReader.agrees` re-verifies `Edit.preserved` on the linked image.

**Blocker:** `RegionTests` and the split `early.sh` build were only checked in isolation. Re-run the full cold build, `audit.py`, and negative controls end-to-end before accepting the split.

### K Author Control & Failure Cases
1. **Brittle port specs:** `ReaderSchedule.lean` hardcodes numeric PC offsets (`matchAt "block" 3`, `matchAt "quad" 2`) and magic fuel bounds (`16`/`24`). Any instruction insertion silently breaks the schedule. Support label-relative or op-anchored cut points.
2. **Coarse diagnostics:** `sourceIncomplete`/`targetIncomplete` conflate fuel exhaustion, decode failures, and non-`Route.stable` ops. Return the failing PC and distinguish budget exhaustion from unsupported instructions.
3. **Opaque `different` failures:** When `compare_blocks` fails, authors face a raw `simp` goal. Report the first diverging tree node/operation.

### Comparison Fairness (Challenging Rust)
- **No shipping Rust** exists for Trail; no production-selection claim applies.
- **`tuned_settle` (`gale.rs`) is not apples-to-apples:** It uses `unsafe` 4-wide NEON, inlines `feed`+`fare` (eliding `Receipt`), and **skips intermediate writes** on cancelling pairs (`*base.add(used)=q2` omits `q0`). K's `batch` is 2-wide scalar, pays multi-call ABI overhead (`settle` → `charge` → `feed` + `fare`), and obeys a stricter exact-ordered-write contract (`Edit.Runs`).
- **`early.lsrm`** shows ~1.000× vs `previous` across sizes/positions and is rightly withdrawn as a speedup.

### How K Could Beat Rust With the Same Guarantees
1. **Fuse `feed` + `fare` in `settle`:** Maintain a running `total` in a register during `feed` (add `(x & 255) + 1` on push, subtract on pop). This preserves exact ordered writes, bounds, and ABI guarantees while eliminating the second pass over `trail` and cross-function call overhead—a structural win even over inlined `gale`.
2. **4-wide NEON append:** Use 4-wide vector loads/stores on non-cancelling runs (which still emit exact ordered writes) to close the ~1.31× `append`/`capacity` gap.
3. **Match contracts:** Treat exact-write Rust (`matched_settle`) as the primary baseline while K enforces exact write logs; only compare against write-eliding `gale` if both share a final-state-only contract.
