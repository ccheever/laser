# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode355.txt, SHA-256 48c6b6d0366533e116bd8091b06bc0a5d1d9f58dc71a79b8a7f061d1ff8fdd0c

**No concrete blocker identified in the supplied implementation.** The revised provenance checks, shared mirrors, layout assertions, initialized outputs and schema pairing support the limited boundary. Add reverse-direction stale-link tests for provider-only origin and type changes, which currently exercise only old callers.

**Keep named outputs and withdraw the direct ABI.** Named results simplify both clients without introducing allocation. Direct returns improve isolated reads but yield only 3.74% faster drains, no established snapshot improvement and no second-target evidence.

The grid advantage predates named results. Integrated parity remains unresolved. Rust’s slice-based drain and K’s per-row calls measure different algorithms, and shipping World remains unmeasured.

Prioritize a checked batch read into caller-owned initialized storage. Validate session, slot, poison and capacity once, preserve partial consumption and failure semantics, and compare against equivalent batched Rust and shipping Rust with paired timings and comparable memory accounting.
