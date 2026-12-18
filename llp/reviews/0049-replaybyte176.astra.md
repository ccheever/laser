# LLP 0049.017.010.001, Byte inputs and register schedules — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/replaybyte176.txt, SHA-256 6cef0d6d8b2b37d0a2bb4d014bfa3061134e4ca653afa3df97aed08565c99b89

**No blocker to keeping this experiment offline.** I reviewed the supplied diff and logs without rerunning them.

`check_source_abi` rejects byte slices from portable quotation. Inspection admits immutable byte inputs, preserves roots through copies, and rejects width mismatches and reads after publication. `ByteAccess.Run` separately requires an unwrapped address within the decoded base’s live view. Equal neighboring bytes cannot substitute for permission. Queried entries remain unselectable.

For each of nine symbols, `verify` rereads executable words at the reported offset and checks them against the query. The mismatched schedule fails at word 14. Lean certifies those words against the authored source for arbitrary tables under the stated memory assumptions. Agreement with the generated decoder additionally requires the canonical 256-byte table.

Optimized Rust matches the ABI, trip cap, and output slot. Pairing within fixtures and crossing Rust and K placements are fair controls. However, flipping one schedule bit always flips placement within an image. Compare both placements before attributing differences to scheduling. The supplied log shows aggregate memory and correctness, but no paired timings.
