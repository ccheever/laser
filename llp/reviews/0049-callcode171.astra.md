# LLP 0049.019.007, Linked callers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/callcode171.txt, SHA-256 4593c7a3dbac5f953a1fd124189986a8673e288ce8dc3823a3a2f0be10989486

**Findings from static review**

- **High — Caller clobbers omit architectural effects.** `Caller::parse` counts callee clobbers for `BL` but ignores its LR write, and ignores SP/FP changes from push, frame and pop. `bl fit; b hit` can pass inspection despite losing the incoming return link. Treat the declaration as a partial register summary until restoration is proved.
- **Medium — Publication lacks a local range check.** `Inputs.check` and `Wide.End` accept an output address of `2^64−4` for an eight-byte store. `Wide.publish` then constructs a second cell beyond the address space. Require an explicit slot-safety premise wherever `Inputs.execute` is used independently. `Wide.connect` already supplies an eight-byte premise.
- **Medium — Inconsistent alignment validation.** `placedEntries` accepts alignment 5 and origin 5. `Caller.checked` restricts caller alignment to powers of two. Apply equivalent validation to linked entries or explicitly retain this as an extraction assumption.
- **Low — Mask rejects valid zero-register reads.** `needs` requires `m.w 31` for `csinc` operands encoded as WZR, although `State.low 31` is constant zero. Several other narrow operations unnecessarily require full X agreement. These are conservative completeness limitations.

The signed branch arithmetic, opcode discrimination and symbolic target association look correct. `Open.lean` appropriately distinguishes W and X agreement, subject to the omitted `Start` definition. Its four cases establish neither general ABI compatibility nor Rust parity. I found no clear unsound mask propagation in the supplied code. No compilation or kernel replay performed.
