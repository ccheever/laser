# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/graphdraft65.txt, SHA-256 054a6ca8713c4902b47044343a35c9cc014cab52f453ee97e2e6aae9b005b21c

**Design challenge:** As a long-lived language design, .044 risks turning K into a dual-source assembly prover. Coupling one Arm64 graph to a K body forces parallel maintenance of portable specs, register schedules, cutpoint invariants, and storage-version proofs. That trades compiler complexity for permanent author tax and brittle ISA lock-in—making the subset a niche escape hatch rather than a general systems abstraction.

**Challenging Rust comparisons:** Comparing K against Rust calling identical hand assembly—or Rust given identical placement—only measures ABI glue, not language advantage. Shipping Rust will match K on isolated loops. K can beat safe Rust with equal guarantees only by exploiting what Rust erases across boundaries: propagating verified loan origins, alignment, disjointness, and range witnesses across fused passes and exits, with custom internal register/vector conventions that eliminate redundant bounds checks, spills, and defensive copies without `unsafe`.

**Query vs. execution rejection:**
- *Read-only graph query* should reject only malformed structure (unknown encodings, duplicate/missing labels, branches mid-instruction, bad syntax). It must report—never silently drop—unresolved obligations, missing incoming lanes, stale flags/aliases, or unproved bounds as diagnostics, without authorizing execution or issuing proof evidence.
- *Verified execution* must hard-reject any unresolved obligation, definite-assignment or W/X/flag/alias violation, unproved bounds/alignment/pre-index update, unmodeled effect, unproven loop measure/fuel bound, or linked-word mismatch against the independently replayed certificate.

**Actionable first-step revisions:**
1. *Programmability:* Replace stringly `unsafe asm` with a typed block-graph surface (explicit block parameters, edges, fallthroughs) before adding proof automation.
2. *Soundness:* Ship the single ISA table, independent decoder, and concrete interpreter first; gate native execution strictly on linked-word certificate replay.
3. *Generality gate:* Enforce a zero-rule-addition freeze across both holdouts and cap proof-annotation overhead so author burden is measured, not hidden.
