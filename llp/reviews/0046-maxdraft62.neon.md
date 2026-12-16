# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/maxdraft62.txt, SHA-256 47e05eca5adf68846b41dd939dc2bd219b59c9d3f3c6ec430461af00656923b8

### Program Assessment & Challenging the Rust Comparisons

LLP 0046.040 diagnoses the right failure mode—the disassembly proves Clang destroyed the 6-instruction inline block with redundant bounds checks (`320–328`, `37c–388`) and GPR↔SIMD marshalling (`fmov`/`dup`/`zip1`/`ext` at `334–378`)—but the 10-RFC program is over-scoped and risks stalling before proving a win. **No RFC is ratified.**

The Rust comparisons are currently skewed in both directions:
- **Shipping Rust** (19% slower) conflates layout/algorithm gains with language control; it proves adoption value, not control parity.
- **Tuned Rust** (12–13% faster) mixes extra graph-shape carry, native indices, and skipped preflight/conversion, and likely relies on unchecked/unsafe patterns or weaker guarantees than K’s `no_alloc`/fuel/bounds-checked `solve`.

**How K can beat Rust with the *same* guarantees:**
1. **Verified zero-guard loops:** Safe Rust cannot elide data-dependent graph bounds (`graph[i]`, `edges[k]`) without `unsafe`. Combining construction-time validated views (.002) with machine-checked native loops (.004/.008) eliminates inner-loop guards *and* per-call `valid()`/zero-scan preflight while preserving stronger machine-checked safety than safe Rust.
2. **Verified register residency:** Safe Rust depends on LLVM heuristics (and Rust `asm!` is an unverified `unsafe` hole). K’s verified whole-loop `.s` units (.004/.007) eliminate GPR↔SIMD shuffles deterministically without leaving the proof boundary.

### Reconciling Scope: System Assembler, No General Backend

The `NOT-DOING.md` fence holds **only** if K never does instruction selection, register allocation, or scheduling: the author/agent supplies concrete schedules, and K solely *verifies* them, emits verbatim `.s` for the system assembler/linker, and *re-verifies* linked bytes. However, .005 (multi-ISA, FP, atomics) and .006 (frames, unwind/CFI, custom ABIs) quietly reconstruct a backend’s modeling and ABI surface. Enforce a hard phase gate: **Arm64 zero-frame leaves/loops only** until they beat matched Rust end-to-end.

### Fatal Omissions, Conflicts & Dependency Risks

1. **Mutation/aliasing gap (.002→.004):** `solve` reads `incoming[a]`/`incoming[h]` while mutating `incoming[i]`. `.002` covers immutable views and defers mutation to "disjoint ranges or a phase boundary" without specifying how to prove non-interference (e.g., `a != i` or read-before-write ordering).
2. **Region-boundary impedance (.000/.004/.007):** Embedding a constrained *region* inside Clang-compiled C invites the exact marshalling/guard overhead seen at `320–388`. Whole loops/functions must be the v1 native unit.
3. **Economics conflict (.006/.007 vs .008):** Whole-call-graph stack bounds and link-time clone checks create global dependencies that will churn caches on unrelated edits unless strictly decoupled from per-function Lean proofs.
4. **Source-to-bytes gap (.005/.008):** The packet’s own K snippet contains `"bic v2.16b, v2.16b, v2.16b"` while the disassembly shows `bic.16b v2, v0, v2`. Proofs must bind directly to the exact decoded bytes emitted to `.s` and re-decoded in `.007`.

### Indexed Decisions & Top Actionable Revisions

- **0046.040 — Revise:** Gate phases 2+ (.005/.006 breadth) on beating matched safe Rust on full `solve` via Arm64 whole-loop control.
- **.000 — Revise:** Drop partially constrained mid-function regions in v1; select only whole private loops/functions with explicit proof profiles.
- **.001 — Narrow:** Defer general allocator specialization and NUMA/cache contracts; ship static layout checks and caller-buffer/scratch bounds for Ibex3.
- **.002 — Revise:** Add read-before-write/disjointness rules for `incoming` mutation and move `valid()`/zero-check evidence into opaque view construction.
- **.003 — Narrow:** Replace brittle implicit copy-record grouping with an explicit portable `u64x2` type lowered to native C/Clang vectors.
- **.004 — Revise:** Restrict v1 to closed Arm64 whole-loop `.s` symbols (no inline-asm inside Clang functions), verifying invariants over decoded words.
- **.005 — Narrow:** Model only the Arm64 integer/NEON/branch subset used by the winning kernel; defer x86-64, FP, atomics, and volatile traces.
- **.006 — Defer (past leaves):** Ship zero-frame, no-call, no-unwind leaf ABIs first; defer custom ABIs, CFI/unwind emission, and transitive stack proofs.
- **.007 — Revise:** Drop compiler-schedule import in v1; verify exact linked bytes/CFG of whole local `.s` symbols with folding/LTO disabled per symbol.
- **.008 — Revise:** Separate cached per-function Lean proofs (keyed on normalized IR + `.s` bytes) from fast link-time checks (.007); enforce wall-time/disk budgets.
- **.009 — Revise:** Split Rust controls into shipping, *guarantee-matched safe* Rust, and tuned `unsafe` Rust; add dynamic counters (instructions, guards, SIMD↔GPR moves).

### Decisive Tests for the Actual Goal

1. **Parity/win test:** Full Ibex3 `solve` (including setup/preflight amortized identically) where K’s `.002`+`.004`+`.007`+`.008` loop achieves 95% CI upper time ratio ≤ 1.0 vs guarantee-matched safe Rust (and matches tuned Rust) with zero inner-loop guards or SIMD↔GPR shuffles.
2. **Soundness witness test:** Independently mutate one instruction (e.g., `bic v2,v2,v2`), one guard, one carried register, and one linked branch; require rejection with a concrete witness.
3. **Economics test:** Unrelated edit incurs 0 Lean reruns, <1% rebuild time, and 0 net retained disk growth.
