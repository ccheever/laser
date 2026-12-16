# LLP 0045, Ibex3 in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/portlang02.txt, SHA-256 3812d2b59bf8223f1a0fd3fa9a38295a430cd26e64582a5d3f0f9dc41f7ff74c

**Not ratifying.** The revised direction holds, but three blockers remain.

**Blockers**
1. **Stale demand.** The corpus counts predate the bare-name and literal restrictions. Recount under each revised grammar before compiler work.
2. **Table rows contradict.** The proposal accepts comment-only lines, but the Revision requires one chunk per nonempty line. Define "nonempty" after comment stripping. Accept on an IR hash identical to the one-line form, and test `//` inside a chunk and `\0` before a digit across a boundary.
3. **Rust baseline is unmatched** in guarantees and linkage (see below).

**Per RFC**
- **Membership:** `expr` and `has_reads` both treat a name before `(` as a call, so rewrite once before either. Under `or`, one predicate flattens into up to 16 guard slots, so test both connectives.
- **Intervals:** no blocker. `expr` splits `and` before `not`, so the parentheses are load-bearing.
- **Window:** `code.window(start,n)` saves four characters over the chain, and the labelled form is longer. Withdraw unless the recount says otherwise.

**Rust challenge**
- Run shipping Rust as built, the matched table, and best safe Rust (`[u16; 256]` indexed by `u8`). Give each `overflow-checks`, the same panic strategy and `forbid(unsafe_code)`.
- Add a Rust control behind the same `extern "C"` archive boundary without LTO.

**Beating Rust with the same guarantees**
- Use cross-language LTO, if native K goes through the C emitter.
- Discharge checks by proof: `as_u32(wire)<<1` against the constant's static length, and shape-implies-width by enumerating the private ROM at compile time. That is a proof, not an assumption about table data.
- Use caller-provided rows smaller than 40 bytes.
