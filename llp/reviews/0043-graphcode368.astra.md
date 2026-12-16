# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode368.txt, SHA-256 94df4fad04d735770a99f933f601c4ed8c7a0439b55a32edfb3a66c920d91a0c

**Remaining findings**

- **High — silent disagreement on publication refusal.** `batch` returns 9 when `publish` returns false. Rust `direct` and `old_batch` discard that boolean. Both harnesses always return true on successful publication. All 9,240 traces therefore miss this disagreement. Inject refusal independently of callback failure and reconcile the decision semantics.
- **High — binding identity is caller-controlled.** Public `HostUnit::new` accepts any 64 hexadecimal digits from its identity closure. Library clients can reuse a prefix across incompatible native tables, defeating stale-binding protection. Derive identity internally and enforce the CLI’s effect checks at this boundary.
- **Medium — incomplete Wasm validation.** `order` checks only the low signed word on success. A nonzero status carrying `-41` would pass. Assert the entire packed result and inject malformed `status32` replies. JS booleans also convert to BigInt zero or one, silently producing valid wide answers.

The existing tests exercise failing argument order, transitive resource claims, panic propagation and repeated arena cleanup. I found no demonstrated regression there.

Native K remains 75% slower than direct Rust. Benchmark equivalent indirect dispatch for batch and trial cross-language LTO with all guards retained. Tagged Wasm improves encoding cost substantially, but +0.46% against tagged Rust establishes no parity.
