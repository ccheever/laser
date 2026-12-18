# LLP 0049.019.005, Inline machine helpers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/inlinecode164.txt, SHA-256 8f1568b238a0bfdf8c205271640a912b546a4b49b38501b7187604b3b876f7fe

**Blocker — helper rows can escape effect checking.** `inline::instruction` accepts any token beginning with `#`. A helper containing `nop #0:` followed by `mov a,#0` passes definition and substitution. `Body::parse` then consumes the first row as a label, discarding its opening frame boundary. The remaining closing boundary reaches `FrameCheck::step` with an empty stack and panics. An interior `nop #0:` can also create a branch destination inside a helper.

Reject labels and layout on every expanded helper row before classification. Validate frame depth explicitly and require an empty stack at completion. Test both public parsing and inspection with first, middle and final malformed rows, including an external branch to the synthesized label.

**Expansion budget is incomplete.** A 200 KiB iteration identifier repeated 16,384 times makes `Builder::emit` construct over 3 GiB of temporary search strings before instruction limits apply. Bound identifier length, charge substitution work and enforce row limits during emission.

**Lean handoff.** `Valid` deliberately accepts either prior register. Only `Carry` establishes the linked handoff. Keep its rejection and the 12-versus-24 witness mandatory. The input bound remains assumed, and `fit` remains unselected.

**Performance.** Four unchanged images establish preservation only. Retain Rust losses. Experiment with scheduling the second group’s independent pair sums before x12 becomes available. Reprove the reordered segment and compare paired timings and memory against equivalent optimized and shipping Rust.
