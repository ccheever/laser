# LLP 0036 grapheme boundaries — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable (claude-fable-5-2), high effort, subscription and no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the grapheme research, RFCs, comparison and source excerpts. Dispositions are in LLP 0036.
**Input:** Laser-Text.d2IiQh/panel/graphemes.txt, SHA-256 ca026a6c8a6417b1eaa2727bb32421d46f0874cc12595d9f46b1164c341a2914

**Verdict: revise both, defer the TypeScript direction.** The pre-registered gate failed, so Rust keeps all eight workloads. This is from reading only; I ran nothing.

**Rust comparison**
- The win is the fused table, not K. Same-table Rust beats shipping by 45–57% on non-ASCII offsets, and K loses to it everywhere (+26–50% offsets, +4–12% CSS).
- The control is uneven: Rust gets `&str` validity free while K re-validates bytes the host already proved. Add a validating `&[u8]` Rust control, and treat K's inability to carry a UTF-8 invariant across the ABI as the finding.
- "Twelve allocations to one" is an artifact. The synchronous shipping path passes `scalars = 0`, so its `Vec` grows by doubling; that is a one-line Rust fix.
- Independence of rounds is doubtful: label k/rust drifts from 29.6% to 24.8%.

**Safety and correctness**
- The decoder and bounds look right; `page < 112` keeps every table index in range.
- Safety rests on retained runtime checks. Lean approved 21 of 32 sites and only `no_alloc` is certified.
- K's class numbers hand-mirror Rust enum discriminants through `as u8`. A reorder breaks silently, so generate the constants.
- Agreement inherits the reference's behaviour. `linker` is set without a preceding consonant, which looks looser than GB9c and is worth checking.
- A zero return conflates malformed input, a short buffer and a bad table.

**Hidden costs**
- Peak live payload rises 32,768 → 80,648 bytes, and `truncate` never shrinks it, so callers retain 8×(len+1) bytes.
- 33,344 executable bytes for a ~100-line scan is unexplained.
- Add the 33,024-byte table, a second toolchain and the Lean dependency.

**Syntax and ergonomics**
- Same-name arguments read well, but `control(c: p) or control(c:)` is easy to misread.
- `History.boundary` smuggles an output into state.
- An order-dependent numeric if-chain is less auditable than Rust's `match` on enums.
- `boundaries` and `count` already duplicate the driver loop the RFC warns about.

**TypeScript direction**
- It is unmeasured, and `count` returns no offsets.
- The script supplies the "trusted" table in-band: memory-safe but semantically arbitrary, plus a 33 KB frame copy.
- Let bridged kernels embed a ROM before going further; the closed-module check currently rejects that.

**RFC coherence**
The rule is coherent: script surface is `pub`, native surface is `pub` ∪ `@export_abi`. It fails loudly and matches `select_entry`. Four gaps:
1. A native caller and a script in one binary need two builds of the kernel, which duplicates `count`. Specify symbol handling.
2. `pub` now means three things. A function shared with other K modules becomes script-exposed and must have a script-legal signature.
3. A "private" function exported to C is more exposed than a `pub` one. Document the inversion.
4. Hidden functions' proofs run but are not published, since the metadata filters on `export_abi`. State that, and fix the "expected 1 to 32768 @export_abi functions" message.
