# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode434.txt, SHA-256 1a50563fb2af52a185b2271fd34056e4305b44a2365660b84956fc8961ee2c90

- **Blocking — Test module resolution.** `mod vx;` in `tests/outcomes.rs` resolves to `tests/vx.rs`, but the new file is `tests/outcomes/vx.rs`. Use the sibling modules’ explicit `#[path]` convention. Run the complete outcomes suite.

- **High — Portable integer facts.** The Wasm approval count establishes neither helper correctness nor which check disappeared. Differentially execute native, forced fallback, Wasm and Pilot against Rust `count_ones`, including all ones, single bits and exhaustive 16-bit inputs. Assert individual retained sites, imported shadows and accumulation overflow.

- **Medium — Local identity and provenance.** The shadow test accepts any compilation failure. Require a valid graph with same-named sibling bindings and assert the ambiguity diagnostic. Test joined-source declaration locations, dependency-only revision changes and `usize` across portable, 32-bit and 64-bit targets.

- **Medium — CLI compatibility.** `!pos.is_empty()` accepts `FILE --local NAME FUNCTION` while rejecting options before the file. Test ordering, malformed targets, duplicate selectors and unchanged record-layout clients.

- **Medium — Return guidance.** Any slice parameter triggers window advice, even for an unrelated literal. Test unrelated inputs, local arrays, explicit `project` and joined Beam diagnostics.

- **Medium — Performance evidence.** Benchmark proven check elimination against equally inlined optimized safe Rust, with matched target features and retained-check controls.
