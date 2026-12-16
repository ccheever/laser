# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/fieldscode46.txt, SHA-256 2b6447b7e32b7c7f223cef43e3fb1eb46a133190eaf88d7b8a2951f82b666fc5

**Three regression gaps**

- **The exhaustive oracle can pass without executing Arm64.** `domain.py` checks assembler-generated pins and builds with `--check-asm`, but never verifies native selection or linked words. A regression that silently selects portable K could pass all 2,282 cases. Require Arm64, inspect every linked block against its independent pins, and include a deliberately incorrect selection that must trap.
- **UBFX register encoding is untested beyond x0.** Every generated extraction and the Lean `shape` sample uses `x0, x0`. An encoder that substitutes the destination for the source would pass every extraction test. Add independently pinned cases with distinct initialized sources and destinations, including x15, and execute them with distinguishable values.
- **The latest-producer restriction lacks a negative replacement witness.** The `hi`/`ls` rejection mutations cover a lone `adds`. An implementation that permanently remembers any preceding subtraction could pass those tests and all ten positive pairs. Reject `subs; adds; lsr; csel hi/ls` explicitly. Also test `"cc"` with a flag writer whose destination is already an argument register, leaving no physical scratch clobber.

**Rust comparison**

`time()` measures population exclusively. Neither the optimized Rust oracle nor the shipping decoder establishes a performance baseline for these fields or selections. Test a K decoder that shares validated descriptor loads and bounds checks across extractions while preserving failure order and ownership. Compare paired whole-loop and application measurements against equivalent optimized and shipping Rust, including memory costs and uncertainty.
