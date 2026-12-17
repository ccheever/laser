# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/indrecheck78.txt, SHA-256 d84395bdc7ec8db1aaaa624b703895fea01b4dbba1ac077bed0f8be8bb91a53b

**Blocking Flaws & Verification Status**
No concrete soundness-breaking flaw is visible in the revised Lean checker snippet. Both first-round findings are properly closed: `pc+1 == to || ws.getD to 0 &&& 0xff00001c != 0x54000000` blocks non-fallthrough entry into all checked `B.cond` sites, and `!p.window` forbids window parents for both `.child` and `.window`. In `windowOK`, `paid < c.start` plus `(to ≤ paid || c.start < to || pc+1 == to)` ensures `paid` dominates `c.start`; `B.HS` fallthrough (`dst w == 2`) with fresh `CMP` against immutable `c.input` soundly grants `c.slot` only when `W(dest) < W(input)`; alignment is enforced via `zeroBit` and exit tests; and `if(c{parent}>UINT64_MAX)return 32` prevents `__int128` overflow in `ask`.

Three non-trivial TCB gaps remain visible: (1) `copyOK`, `loanOK`, `indexedEdges`, and part of `checkWord` are omitted from the packet; (2) `Visit` remains abstract over concrete ARM64 branch outcomes; and (3) the Rust→C guard emitter is unverified against `validImage`—the `EXACT_BODY` `demand < n` check only validates tested fixtures, not guard-to-spec equivalence.

**Challenging the Rust Comparison**
Dropping speed claims vs. Rust is right, but the comparison itself is still asymmetrical. LLVM already eliminates most bounds checks in idiomatic Rust (`iter`, `chunks_exact`), so any meaningful baseline is only data-dependent or windowed indexing. There, this checker trades a larger TCB (unverified guard emitter, abstract visit, separate alias/typing checks) and 72/521 default ceiling rejections for a *stronger* property (a proved step/termination bound) that safe Rust does not offer.

**Faster K Route Preserving Guarantees**
1. **Tighter K-bound (additive windows):** The 72/521 failures at 10M reflect coarse multiplicative charges (`(W/stride)*parent`). Adding a monotone-cursor rule—where `c.start` loads `W(dest)` non-decreasingly across `paid`—reduces the charge to `W/stride + parent`, preserving exact termination and memory guarantees while slashing K.
2. **Faster K-guard:** Because `stride ∈ {1,2,4}` and `STATIC_LIMIT ≤ 2^42`, replace `%stride`/`/stride` with bitmask/shift and replace `__int128` with `uint64_t` early-rejects against `STATIC_LIMIT` before multiplying, preserving identical rejection semantics with lower entry overhead.
