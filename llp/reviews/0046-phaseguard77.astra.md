# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/phaseguard77.txt, SHA-256 c8e72979b74ae20dcd663f64efe542b12e3ec4d765b22c1e17fba9790c8cf0d3

**Objection withdrawn.** Under the stated trusted-host assumptions, neither a different array nor an offset-bound reader can satisfy this boundary.

- `loans()` requires both roots to be `Source::Address(arg, None)` for the same immutable argument. Even `at(edges, 0)` is excluded.
- The runtime guards independently enforce byte-zero identity for distinct roots. Copied cursors share an already-checked root.
- The clock guard establishes exact byte coverage of that argument.

Subsequent stride-aligned cursor movement remains permissible, subject to the replayed bounds and edge facts. That does not undermine entry-view identity.

The complete adapter resolves my previous objection. No performance conclusion follows from this change.
