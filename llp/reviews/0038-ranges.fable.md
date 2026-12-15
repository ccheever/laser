# LLP 0038, Cached source ranges — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the initial cached source ranges port, research and Rust comparisons. See LLP 0038 for revisions.
**Input:** Laser-Ranges.8Acny9/panel/ranges.txt, SHA-256 4a3ad15aba35953977cea8d6f8c7906b27844b12d0f5643b8408d9780a0e3f44

**Verdict.** Experimental section: **revise**, isolated builds only. Adoption: **no**; the method's own parity bar fails. Reading the patch, I found no divergence from the deleted loops on eligible input.

**Measurement (blocking)**
- Parity is undefined. The noise rule only detects separation, so "open" is not parity. Define an equivalence margin.
- Against aligned Rust, K is never faster in integrated ops and is slower on layout ordinary/center (+4.2–4.7%, both links); corpus layout is +1.9–2.8%. The gain over prior belongs to the algorithm: its Rust transliteration gains more.
- Against ship, the stack is slower on 6/12 layout and 7/12 one (single +29–31%). `one/single` regresses +4.1% against prior.
- Section ship, prior and aligned run the same reconstruction, yet preserve reads +20.2 versus +43.3, and aligned/single reads +45.6 default, +18.2 relinked. No section arm times shipping code. Trust section signs only.
- `matched.rs` transliterates K's cursor, windows, packed u64 and the proof artifact `first > key`. Add a direct-write Rust arm and report forced timings (native K omits checks Rust keeps).
- K's section wins (tabs, refit) measure lead-byte counting: one tail group holds 909 of 1,161 bytes.

**Semantics and ownership (blocking)**
- Table shape is inferred from lengths, never validated. "éé" with three rows and one glyph at key 0 returns valid=1 with a row unconsumed. "éa" with three rows takes the ASCII shortcut and reads wrong rows. Pass explicit identity/ASCII flags and require `after == sources.len` when `upper == hi`.
- The cursor is forgeable: `{valid:1, next:1, stop:2, span:X}` on two rows emits X. Tests cover only `next > stop`. Make it opaque.
- No postcondition is new. Prove `valid ⇒ next == old.next + len` and delete the Rust asserts.
- Failure panics mid-paint. Validate at eligibility, or truncate and fall back to the general painter.

**Syntax and ergonomics**
- Replace the packed u64 with two u32 output slices: same 768 bytes, no hand-synchronized pack sites, no RFC.
- Nine positional arguments with adjacent u32s and bools; `valid` collapses every failure cause. Return a reason code.

**Tests**
- The oracle restates the spec, so independent endpoints are never compared with shipping code. The integrated comparison uses six inputs and a uniform 8301 shift. Keep the deleted loops as a test-only reference; add collapsed whitespace and clipped bidi.

**Beating both**
- Cache per-run cluster ends and cell indices at shaping time. Per-line work becomes edge clusters plus pen rounding, removing rediscovery and byte counting in either language.
- Hoist scratch to one per line; per-run zeroing of 768 bytes is unmeasured and hits short lines.
