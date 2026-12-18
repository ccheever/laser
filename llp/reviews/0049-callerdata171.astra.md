# LLP 0049.019.007, Linked callers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/callerdata171.txt, SHA-256 5958535b3392bd657ac9df5bc8152918c701d9d49988958295a7bd88dbc774cd

**Rust contract objection resolved.** All rejection cases supply initialized, aligned, disjoint storage covering the declared extents, including `MAX+1`. Both guards are checked. Null nonempty buffers are confined to K-only calls. The sentinel count passed to Rust `hit` is legal under its stated contract.

**Second proof objection resolved.** `two` constructs the actual intermediate CPU `b`, establishes its loaded register value and memory contents, and uses that same `b` for the tail-call leaf and portable evaluation. Both results agree on `parity (answer s)`.

**Remaining coverage gaps.** The oversized-capacity case has an empty source. Add a nonempty source to exercise early rejection before source access. Also test oversized `hit` directly with `used = 0` to isolate its capacity check from sentinel-count rejection.

No remaining blocking objection from static inspection. Lean elaboration and execution remain unverified.
