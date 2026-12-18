# LLP 0049.019.007, Linked callers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/callfinal171.txt, SHA-256 ebe3838da28be84be92cbec77c6939657f47cc1d31c682b689990317b1e83a44

**Verdict — no blocking defect found in the scoped machine proof by static review.** One Rust contract discrepancy needs correction.

- **Rust:** `compare.c` passes null pointers with nonzero declared lengths on rejection cases, contradicting both exported Rust safety contracts. The implementations reject before accessing storage. Document that exception explicitly or supply conforming buffers. The differential results currently include out-of-contract calls.
- **`Run`:** `scratch.kept` now establishes preservation of x18–x28 and full v8–v15 across the composed execution. FP, LR and SP are separately restored. `ReturnLink` establishes alignment and representability only. It permits zero and unmapped destinations.
- **Caller:** Signed branch resolution, frame balancing, initialized spills and actual continuation checks look coherent. Extraction, symbol association and parsing remain trusted. Query-time Lean compilation checks the generated certificate. Application-specific execution proofs remain separate.
- **Second proof:** Clamp/parity demonstrates reuse with two register assignments. `Two.portable` remains separate from `Two.two`. Connecting the portable evaluation directly to the actual consumer arguments would strengthen the example.
- **Testing:** Six reported runs cover 8,233 cases each using the same deterministic corpus. Reversed spills and stale counts receive local semantic controls. Add matching linked mutations for stronger coverage. Correct the stale “Never run either image” harness comment.

**Keep Rust.** Its current implementation closely follows Gold. Future performance comparisons need independently tuned, fused Rust alongside a matched caller, with paired timings and memory measurements.

No execution performed.
