# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/fields46b.txt, SHA-256 a1757584963afba53768d1d12f61cb003efb9d8d38f51e079ab6f3108d2effdc

Two implementation blockers remain in the supplied code.

1. **Return exclusivity.** `scalar` accepts returns anywhere, while `validate` requires an ordinary final return. Split the body into a return-free prefix and exactly one terminal form. Validate both comparison operands and both return arms independently. Reject early returns and nested selections.

2. **Flag clobbers.** `register_block` has no explicit NZCV handling. Derive `"cc"` from validated flag writes independently of register clobbers. Test emitted constraints directly. Linked instruction pins and offline sample proofs cannot establish compiler-visible clobber correctness.

Optimized Rust can already express extraction and conditional selection directly. Shipping Rust remains a separate baseline. K’s opportunity is to eliminate redundant extraction and comparison instructions through verified reuse of initialized registers and live flags, retaining the same totality and ownership guarantees.
