# LLP 0047.010.003, Register placements — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/placecode105.txt, SHA-256 426b49001efb30392f5b7d11947c6e7c8a1374f40ec8fb45e0dd87142af53f86

**High — Operand identity is lost during expansion.** `Places::check` assigns a line’s tag to every expanded word touching that register. A helper that writes raw scratch x9 before reading its named x9 argument can therefore manufacture a valid definition. Test this alias explicitly, including implicit `rowaddr` bases. Preserve operand provenance through expansion or reject such collisions.

**High — Replay does not independently establish operand placement.** `expected` and `image` come from the same `words` vector. Swap the two sources of `bic x4, x2, x5` before emitting both. The masks, tags and owner proof survive while the result changes. Bind independently captured source requests to decoded operand positions, widths and roles.

**High — Header and graph correspondence remain external assumptions.** A one-word `ret` with locations `[9]`, initial and results `[73]`, named and needed `[[73]]` passes placement validation without establishing that the caller supplies x9. `follows` also quantifies over walks in the supplied graph. Require explicit agreement with certified ABI inputs, outputs and decoded successors. The induction itself appears sound under those assumptions.

**High — Physical decoding overaccepts.** `0xf8696805` (`ldr x5, [x0, x9]`) matches the scalar memory mask. `effects` omits x9 and invents x0 writeback. Reject unsupported addressing modes explicitly and test this word even if another checker currently excludes it.

**Performance — No placement timings are supplied.** The prefix fixture also uses x4 for status, missing the proposed dead-register reuse test. Compare against shipping Rust and equally specialized optimized Rust with identical failure-prefix behavior, validation and preparation. Record paired uncertainty, layout sensitivity and memory costs. Separately try unrolling K’s prefix loop with ordered zero checks and stores to reduce loop overhead while preserving early failure. Keep Rust pending evidence.
