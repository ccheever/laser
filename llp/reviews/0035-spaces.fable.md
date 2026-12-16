# LLP 0035 constraint-space ownership — Fable via Claude CLI (fable, Anthropic plan)

**Date:** 2026-12-12
**Method:** Independent read-only design review, one pass. The same packet went to every reviewer for this stage. Review predates the final revision.
**Input:** Laser-Spaces.3epLLs/panel/spaces.txt, SHA-256 `cebc36e92e6775cd1b1e6d66bbaa7f3c371c7ff3c10db18837c36e341d2fc750`
**Redacted:** No substantive redactions. Trailing whitespace normalized.

**Decisions.** Keep Rust. Do one bounded second pass before moving on, since it can redirect the language. Keep the nested-row change as an unpromoted trial. The reserved long run cannot rescue this build: K already loses to matched Rust on warm, churn and burst.

**1. The loss is unattributed, and burst looks non-causal.** `burst.rs` never interns a space, yet K is 8–10% slower and 5–7 MB heavier than both controls. A table needing 229 KB at 2,048 rows cannot explain that. Identical-binary repeats cannot expose build, layout or allocator perturbation. Matched Rust differs four ways: inlining, no status or session index, no `RefCell`, no fuel facet.
*Test:* count store operations by kind per job in every arm. Add matched Rust behind the same out-of-line `extern "C"` signatures and `RefCell`, and K under the ThinLTO recipe. If burst makes near-zero calls, its delta is a harness artifact.

**2. The hold path pays for missing language features, not ownership.** A count bump is written as a 96-byte row copy out and back, behind a slice length check, op code, status and `borrow_mut`. The cache-hit comparison at `fragment.rs:657` decodes nine words first. Numeric op and status codes undo the named-result lesson from the fragment port. Ownership stays partial: Rust performs every edge hold from untyped words.
*Revise, mirrored in matched Rust:* split `edges` into `peek`, `acquire` and `release`; add `matches(id, words)`; update `refs` in place.
*Test:* linked acquire shows no row-sized load or store; time each step on the replay below.

**3. Both workload domains are weak.** Direct jobs intern twice, retain once and release three times on values that die immediately. Integrated jobs have repeat intervals up to ±15% and unknown store share, so spanning parity carries no power.
*Test:* record the real store-operation stream from retained, large and grid. Replay it in-process for a second or more per arm. Report store share of job time and chain-length histograms for `hash&mask`, `id&mask` and `hash&63`.

**4. Nested rows are admitted in the C emitter and justified only by ergonomics.** Legality depends on the backend, the error names a mangled local, and the hot path may want the opposite layout: small hot rows with a cold payload.
*Test:* differential of Pilot, sanitized native and flattened rows on the old compiler, over generated nested shapes with interior padding and repeated records, under growth and refusal. Compare nested, flattened and split layouts on the replay. Move admission to elaboration with a source span.

**Beating Rust.** Matched Rust's medians beat the original by 49% on warm and 21% on churn, so K's −27% is the table design, which Rust can have. K's own edge is proof: an owner invariant that every stored link is `NONE` or in range, checked at the store, removes chain-walk bounds checks that safe Rust keeps. Add row projections, read-only owner methods and record inputs.

**Confidence.** High on 2 and 3; medium on 1, since fragment insertion is not in the packet; medium-low on 4. Reading found no stale-snapshot bug.
