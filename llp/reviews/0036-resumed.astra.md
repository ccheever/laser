# LLP 0036 and 0036.006, revised scheduled port — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0036.006.
**Input:** Laser-Steps.5iDB7M/panel/resumed.txt, SHA-256 a20c10754c640c793c47f8bb7fde13d0688cf51df1438308913a02c5c0288911

**Continue the revised port experimentally. Retain shipping Rust and accept the withdrawal of 0036.006.**

**Correctness and ownership**

- Separating `Transition` from `History` fixes observable equality. Host-owned cursors, synchronous exclusive loans and a single host-appended endpoint simplify cancellation considerably.
- The supplied build script substitutes `initial.rs` for `forced` and excludes its suspension instrumentation. Direct forced kernel tests therefore cannot establish revised forced-adapter equivalence. Run the revised adapter under both check modes with identical cancellation and progress tests.
- The replacement drops the original conditional `no_std` prelude import. Verify that configuration and generated binding compatibility.
- A short estimate can cause duplicated scanning before the next checkpoint. Logical charges remain correct, but physical work per poll increases. Measure worst-case poll latency and retry frequency.
- Preserve the leading Indic linker discrepancy as an explicit compatibility regression test and investigate Unicode correctness separately.

**Ergonomics and syntax**

`bytes_consumed` and the separate transition result improve the interface. Rename `used` to `scalars_consumed`. Distinguish insufficient capacity from malformed input so retry eligibility is explicit. Document that `written` alone identifies committed storage, since the initialized vector length can exceed it across suspension. No scheduling syntax is justified.

**Comparison and optimization**

The revised Rust comparison is substantially stronger. However, `trusted` replaces decoding only in the scheduled path. Its synchronous scanner still validates bytes. Add a genuine synchronous `&str` control and measure the public scalar API separately. Exercise all four consumers, realistic estimates and varied starting budgets. Require simultaneous parity bounds against shipping and competitive Rust across both link orders.

The clearest missed opportunity is mixed text. A `4 * quota` window usually fails `text.len <= quota`, even when its first quota bytes are ASCII. Validate that bounded prefix, process it when entirely ASCII, preserve CR and Prepend semantics, and otherwise fall back unchanged. Give Rust the same optimization.

**0036.006**

Both hints grow text by 24.7%, and scheduled gains remain uncertain. Decoder-only deserves further diagnosis. Require unrelated positive examples, aggregate expansion budgets and complete stack accounting before changing compiler policy.
