# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode287.txt, SHA-256 a17cb1ccbb7011d26dee23ba712964b66be57edcfca4ba4f6ce1ef8b0fb6257b

**P1 — Argument labels.** `call_operand` checks only the writable temporary’s label. Neither shown lowering loop passes other labels to `check_arg`. Swapping `i:` and `n:` after a correctly positioned edit could silently exchange two `u32` arguments. Validate every runtime label against its formal position before lowering. Test both local and imported calls.

**P1 — Multiple forwarded edits.** Pilot’s imported-call path stores one `moved` slot. If two original editable parameters qualify for transfer, the second overwrites the first, leaving `Val::Unit` in its argument slot. Explicitly limit suspension to one candidate or track every transfer. Test an imported forwarder with two distinct roots and observable writes to both. The current `both` test overwrites `y[0]` before checking it.

**Nested storage.** The recurrence and widened multiplication look sound. The packet lacks execution evidence at maximum depth and a nested invalid-path regression.

**Performance.** Pilot’s `make_owned()` followed by `clone()` risks redundant deep copies. Detach directly into the temporary. Benchmark equivalent checked Rust with identical initialization, suffix observations, trap ordering, and reusable-buffer controls. No timings establish parity.
