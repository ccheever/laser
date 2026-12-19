# LLP 0049.017.012.000, Four word registers at the cut — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/quadcode232.txt, SHA-256 1a8eee4f633d398fd5dcddaee25dbe99a64e14acb79b37756513a3fdda2931f3

**Code Review (No Concrete Soundness Bugs Found)**
The counted Arm64 vector facts, `ldr q`/`ldp q,q` reads, and clobber tracking are sound within the proof model:
- **Facts**: `Cut.facts` uses slots `≥ 2`; `fits` checks `establish` at entry and every reentry (including scalar tails); `walk_ok` applies `specialize` only after `Holds` holds.
- **Reads & Aliasing**: `Quad.apply` erases `.derived` addresses on use, checks `writes` against `32+d` for S/Q/V, requires full-vector liveness on `insert`, and `pair` guards the full 8-word `.span` before reading. `cycleFor` enforces `Nodup` across all frame/cut slots.
- **Proof-Model Limitations**: `Quad.decode`/`apply`, `addressSpan`, and `block_run` are trusted models of little-endian, non-atomic, single-threaded memory, not linked to an ISA semantics.

**Actionable Tests**
Add negative tests for `v8..v15` in `clobber`/`keep`, `ldp` with `d == b`, scalar tail violating `keep`, and `insert` into an uninitialized vector.

**Rust Comparisons & Speedups**
Unmeasured timings leave key risks: comparing against iterator Rust without inspecting LLVM asm, testing only L1-hot 4,096-word arrays (hiding short-tail setup and streaming bandwidth), and ignoring ABI overhead.

To beat shipping Rust with identical guarantees:
1. **Peel the scalar tail**: Both `score` loops run `movi v3.4s,#1; add v1.4s,v1.4s,v3.4s` and re-test `cmp w1,#8` per tail element to maintain `keep` at `visit`. A separate exit tail removes this.
2. **4-way unroll + 4 accumulators**: Match Apple Silicon width with two `ldp`s/iter and distinct mask/accumulator registers.
3. **Post-index loads**: Proving stride-based pointer advancement eliminates per-iteration `add x6,x0,w4,uxtw #2`.
