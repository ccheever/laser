# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/direct46a.txt, SHA-256 bc3aa83b344ec271896707f6da3b956897741eb15b46160d786fb2163c59fdad

**Verdict:** not ready as ordered; four blockers. Review only, no ratification. I ran nothing.

**Blocking**

1. **Evidence doesn't motivate machine leaves.** The listing shows a call, a stack result and a row copy; the LLP admits no instruction is identified as the cause. Fix the decoder in ordinary K first (direct row writes, then 008).
2. **Certification conflict.** `emit_assembly` rejects certified functions, imports and externs, yet `decode_inst` carries `certify no_alloc` and 001 requires it on both paths. No leaf can serve the decoder. Add per-function exclusion with an explicit trust boundary. `force_all_checks = true` also confounds timings.
3. **The leaf can't win.** A separate leaf behind a status bridge never inlines. Rust's `swap_bytes` and `count_ones` should already lower inline to `rev` and `cnt`-based sequences (unverified), so 002 and 005's showcases tie at best, then lose the call. Author loop kernels, or add inlinable pinned operations, on a kernel a trace shows LLVM missing.
4. **009 checks a binary that isn't timed.** Verify words statically, post-link, on the shipped artifact. Clang as both assembler and test oracle isn't independent.

**Other corrections**

- **000:** `Instruction` has 38 field bytes plus 2 tail padding; `Batch` has 10 plus 2. Require named, zeroed padding, or 006's byte comparisons read indeterminate bytes. Natural offsets are a tripwire, not control; say so.
- **001:** "Prefix may have been written" and "zero committed rows" need one definition and a test. Count-then-fill decodes twice; prefer one pass under a proven `rows ≤ bytes` bound. Move stack certificates to their own RFC.
- **002:** P0 includes a view and a vector reduction that need P1's 005–007; restrict P0 to scalar registers. State x86_64's fate, since current code supports it.
- **003:** Cheap; do it first. Report bridge instructions and an evidence level per field.
- **006:** Trusted mode's length guard is unspecified; derive it from the footprint and test lengths 0–17 there. Label write replay differential-only.
- **007:** A base without a length forecloses loops. "No flags" bans `cmp`, `csel` and `adcs`; NZCV is caller-saved, so allow it as define-before-use scratch.
- **008:** The strongest proposal, but ordinary K and, by its own admission, a workload change. Promote it; it also raises the 53,687,091-row limit about tenfold.

**Rust comparisons (LLP, 004)**

The 23%, −18.8% and 26.4% figures varied checks and call boundaries, so the LLP's own decision rule excludes them. The 524,288 versus 2,096 bytes is unlabeled. "Matched" Rust written by the K author risks a strawman; shipping Rust does different work. Report both, behind the same non-inlined boundary or both cross-LTO'd. Pair certified portable K with safe Rust and trusted K with `unsafe` Rust, never across.

**Beating Rust at equal guarantees**

- One up-front capacity proof replaces per-row checks that safe Rust keeps.
- Export totality and loans to Clang: no panic edges, `restrict`, range facts.
- Fuse decode into the consumer so no row materializes.
- An inlinable checked leaf with footprint and bit-vector proofs matches `unsafe` intrinsics with stronger evidence.

**Order:** 003, 004, 008, 001, 000; machine work (002, 005–007, 009) once a trace names an instruction.
