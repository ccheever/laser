# LLP 0049.019.005, Inline machine helpers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/inlinerev164.txt, SHA-256 c47272cdf4dc4846d0dace39978e39e28d1ede27b8b201e62a1b99ae9e9ccbdb

**Assessment:** `Revision` and `Flags and stopping rules` tighten the contract (`stores` mode, alias checks, `sets nzcv` vs `clobber nzcv`). One implementation blocker remains: `inspect::analyze` walks flat `words` without call-boundary hooks. Without boundary metadata in `Plan`, a `clobber nzcv` helper ending in `cmp` leaves `state.flags` live for the caller, violating exit invalidation, and `sets nzcv` cannot distinguish its own flag write from an inner clobber.

**Discriminating test:** Write a `sets nzcv` helper that executes `subs` then calls a nested `clobber nzcv` helper (`choose`), followed by caller `b.ne`. Inspection must reject it because an inner clobber cannot supply an exported flag result.

**Rust comparison:** Retaining the prior Willow Rust comparison adds no signal. Those warm-buffer runs had unexplained 19–82% losses and no shipping Rust control; bit-identical output already proves zero runtime delta from extraction.
