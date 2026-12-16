# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/sweeprev63.txt, SHA-256 5dc79f55da2cc82c8c3a816d6e59f7661de0caea6c205c18d5c39eac7db7afa3

- **Selection remains underspecified.** At `--asm` selection, compare one typed-IR iteration against an independently decoded symbolic step. Require canonical counted loops on both sides, equivalent guards, exact cursor/count initialization, zero-trip identity, complete memory effects and exit bindings. Reject unsupported shapes. Matching the hand listing cannot establish these properties. Keep source proof and `--prove-asm` success unavailable until independent Lean support exists.

- **The graph test needs a convergence-sensitive witness.** Use three rows at offsets 0, 4 and 8. Row 0 uses one bit and has an exceptional edge to 4. Row 4 falls through to 8 and kills that bit. Row 8 has successors 0 and 4. Starting from zero, pass two changes only `after[8]`. The sweep must preserve that incoming difference despite producing no local difference. Correct convergence takes three passes. Dropping the accumulator incorrectly returns two. Exercise each lane and exhaustion at limit two.

- **The Rust comparison remains open.** Give optimized safe Rust identical validated storage, run discovery, vector scheduling and access to the same native leaf. Include unsplit optimized Rust and shipping Rust separately. Measure paired whole-solver costs, uncertainty and memory across both graphs. K could win by recording run boundaries during validation, retaining vector state across exceptional rows and inlining short runs. Give Rust those opportunities too, preserving observable passes and failure behavior.
