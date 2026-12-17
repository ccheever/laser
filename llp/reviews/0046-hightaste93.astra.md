# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/hightaste93.txt, SHA-256 962841a0fb2bb560d8568517c64a20678cb314384d3f4840dca33b745107d316

## What I like

Portable K is at its best when I can read the algorithm and its obligations together. `edit incoming:, edit after:` makes mutation conspicuous at the call site. `validated links(data:)` gives a name to a structural fact. `certify no_alloc` makes an important promise independently checkable. Preserve all three.

I particularly like `r.op in (...)`, explicit wrapping arithmetic in `relative`, and `code.tail(start).take(n)`. Their meanings survive reading the code away from its declarations.

## What I dislike, ranked

1. **Structural knowledge is expensive to express.** A graph row exists in the programmer’s head across `i-4`, `i+3`, `a>>2`, alignment checks and loop invariants. The compact solver changes the units of some columns while retaining identical slice types. This is the largest opportunity for silent mistakes.

2. **Failure semantics leak into ordinary arithmetic.** `ALL` means invalid input, a complement mask and a possible successful digest. For example, `data=[0,0]` and `values=[ALL]` produce the invalid sentinel through a valid gather. The caller cannot distinguish those outcomes.

3. **Portable parallel computation reads like transcription.** Eight `Row` fields, four accumulators and repeated stores obscure the simple relationship between killed and generated bits. Reviewing lane correspondence requires disproportionate attention.

4. **Resource accounting dominates composition.** Understanding `affordable` requires reconstructing the provenance of `42`, `41`, `9`, `61` and `30`. Repeated facets are comparatively harmless.

5. **Everyday papercuts.** The unused `i` in `cache_use`, repeated widening and narrowing, `^ALL` for complement, and membership’s 16-alternative ceiling all interrupt otherwise fluent reading.

## Compiler traps

The packet documents displaced guards and a repaired record-prefix inference failure. Keep testing equivalent predicate groupings, partial reads, conflicting strides, and links into record interiors. Test that extracting a helper preserves proof availability and lexical loan boundaries. These are regression risks, not established current failures.

## Performance hypotheses

K could beat optimized Rust by exploiting validated row geometry across calls to eliminate repeated checks, scalarizing `Row`, and retaining fallthrough values across iterations. Measure each independently, preserving fuel accounting and ownership guarantees.

Give optimized Rust identical layouts, pass caps, carry logic and caller storage. Separately measure shipping Rust end-to-end, including conversion, validation and scratch initialization. Report paired uncertainty and peak memory. The packet establishes neither parity nor superiority.
