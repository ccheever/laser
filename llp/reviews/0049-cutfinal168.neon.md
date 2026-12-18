# LLP 0049.019.005, Inline machine helpers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/cutfinal168.txt, SHA-256 c87bafdb35752a8fd96db62a37462cf79194d2a27fa680af2f463fd5d94ce901

**Verdict: Keep** the revised proof design and label export; keep Rust in production with no speed claim.

### Concrete Residual Blockers (Scope & Evidence, Not Soundness)
1. **No whole-program linked proof:** `fit` and `hit` are verified separately on one shared memory fixture (`Sample.lean`, `Handoff.lean`); the caller handoff is not formally bridged.
2. **Unresolved performance evidence:** Shared-machine noise (active builds) swung the byte-identical assembly control from `-3.3%` to `+2.6%` at length 17, left ~1% cost vs. matched Rust NEON at 4,096 unresolved, and lacks any equivalent tuned or shipping Rust application comparison.

### Design & Proof Review
- **Optional label export (`--with-labels`):** Sound trust boundary. Requires `--with-source` and `--proof-input`, rejects duplicates, serializes `BTreeMap` entries deterministically as byte lists with hard caps (4,096 labels, 256 B/name, 64 KiB total), and never splices Lean identifiers. `location?` enforces uniqueness and membership in `Laser.Dispatch.labels`.
- **First-hit proof & Bind setup to use:** Sound and non-vacuous. `Trace.First` pins single transitions and rules out earlier eligible stops; `First.split` binds `Mask.scatter` directly to the witnessed continuation and exact write log. `beforeLoop` and `lastCut` in `Visit.lean` force `Lpattern` to execute before `Lbig`/`Lscatter` and reject a third `Lscatter` visit before publication. `agrees` remains free of label premises.
- **Controls & native harness:** Negative controls cover missing/inverted labels, bypassed setup, skipped lookups, reentry, clobbered `v31`, swapped stores, and fuel exhaustion. `visits.c` enforces `#ifndef NDEBUG` and runs only unchanged, byte-identical code; altered images stay proof-only.

### Faster K Retaining Guarantees
Software-pipeline `fit`'s 24-word loop (overlapping next-block `ldp`/`uaddlp` with current-block `tbl`/stores) to hide the `fmov`→scalar-prefix latency. `Live.check` and `Mask.Located` still hold if `v31` stays untouched and `Lscatter`..`Ladded` remains contiguous.
