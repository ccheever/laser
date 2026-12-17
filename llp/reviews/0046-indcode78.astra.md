# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/indcode78.txt, SHA-256 f894ae77161357ca336f3357fa94589c4b30120d932222bfb4c3559e997dd771

**Blocking — alternate entry into `B.HS`.** `targets` recognizes conditions 0–3, but `checkWord` excludes non-fallthrough entry only for conditions 0–1 (`0xff00001e`). A branch can bypass `cmp w11,w7` and land directly on `b.hs invalid` with carry clear from an unrelated comparison. The fallthrough then grants window positivity based on the lexical predecessor. An aligned loaded index equal to the cap can consequently reach the indexed ADD. Actual branch behavior is entirely consistent with this failure. Reject alternate entry into every flag consumer that grants credit, including `B.HS`. Add a negative test with stale carry and an index exactly at the cap.

**Potential blocking — nested reservation order.** `controlOK` permits a child whose ascending parent is a window. The emitted guard multiplies child credits before scaling window credits by their parents. For a chain `P → W → C`, this appears to omit `P` from `C`’s aggregate allowance. The guard excerpt ends early, so I cannot establish whether later code repairs this. Require acyclic dependencies and checked multiplication in parent-first order, or reject unsupported nesting. Test two parent passes with a fully consumed child on each window step.

The `advance` and `reservation` lemmas look correct. Their application still depends on establishing the machine-level premises. In particular, retain the distinction between raw entry X counts and decoded W counts. For descending indexed accesses, verify that `.stepped` cannot survive register reuse or reinitialization. The supplied excerpt omits that transfer logic.

**Performance.** The historical 2.2–2.4% deficit concerns a separate variant and establishes no result for this implementation. Compare equivalent validation, sentinel handling, traversal order, SIMD width and early exits against both optimized and shipping Rust.

My first K experiment would replace each pair of alignment branches with `tst wN,#3; b.ne invalid`, teaching the checker to derive both zero-bit facts from the guarded fallthrough and enforcing exclusive flag provenance. Then investigate folding immutable-index validation into the existing SIMD scan, preserving observable error ordering and tying validated facts to the exact view and cap. Measure paired integrated timings, branch misses and memory costs before adoption.
