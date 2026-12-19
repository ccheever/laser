# LLP 0050.001.008, One contract through linking — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/schedule185.txt, SHA-256 4ec3ff1bc98a7eaaeab898a35b961e6be78c8b7a7f59aaf27a8d0813438b7551

**Verdict — proceed with the private trial.** No remaining correctness blocker is evident in the supplied material.

- Directed replay preserves ordered edits, including unchanged writes. `Away` excludes the publication base, while retained `SlotFor 8` excludes the upper word. The distinction is sound.
- Direct and two-edge witnesses establish actual linked transfers, publication, and return through the saved link. Loader, adapter and continuation execution remain assumptions.
- Independent initialization, poisoned results, whole-buffer checks and prefix consumption address the inherited-write defect. Add an explicit invalid second opcode after one successful store to isolate that failure path.

**Comparison.** The matched Rust controls are credible, though opcode checks alone cannot establish equivalent optimization opportunities. Inspect complete hot paths, dispatcher geometry and alignment. Separate warm-storage results from fresh-buffer costs. Five processes limit uncertainty resolution. Retain both links, duplicate controls and the reporting threshold.

**Faster K experiment.** Replace the initial minimum calculation with separate empty-input and empty-capacity guards, then count down capacity directly. Positive validated widths bound iterations by input length. Reprove identical failure prefixes and access permissions.

**Next priority — yes.** Freeze both compiler and proof library. Give a fresh author a different algorithm and count shared changes, unsupported instructions and added assumptions. This trial demonstrates reuse after library extension. Independent transfer remains future work.

Timing remains incomplete. Retain production Rust.
