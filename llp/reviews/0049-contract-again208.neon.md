# LLP 0049.017.011, installing loop proofs, code review — Neon

**Family:** Neon
**Provider/runtime:** Google google/gemini-4-neon via OpenRouter
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results of the revised loop installation trial. Binding measurements were in progress.
**Input:** Laser-Ibex3.M7rKdG/panel/again208.txt, SHA-256 9dd66603965f23aeb8b40df2b87d81a4056eeb8b0cc96ed8e628655f0b6bebc4

**Decision: Keep experimentally; revise cost reporting and loop-library duplication.** No runtime, selection, or compiler change. Keep Rust in production.

**Soundness & Resolved Objections**
The revised boundary is sound within the supplied model. Because `Fragment.hole := 2^32` cannot decode, `Fragment.install` transfers `Edit.Runs` and exit classification when `fits = true`. `Install.lean` requires exact portable source equality (`matchesBody`), per-link modules still prove `start`, loans, frames, callers, and publication, and `audit.py --loops` checks SHA-256, `samefile` inodes, and non-shadowing. Standard axioms only; no `sorryAx`.

Prior objections are addressed:
- `badPC` moved to `AtEntry`, removed from prelinked loops.
- `Changed.lean` shows identical machine words with altered portable cancellation fail `matchesBody`.
- `Boundaries.lean` (`delivery`) shows post-publication carrier clobbering passes plain return but fails `Fir.delivery.test`.
- Linked binds no longer duplicate `FeedSource`/`FeedRelation`.
- Carrier scope is qualified (`refill` varies `x6`/`x7`; `feed` stays `x6`).

**Scope & Cost Cautions**
Scope is single-replay proof reuse, not persistent caching or parity claims. Current revision cost is unverified: `cost.log` (~0.3 s) measures only the *first* version's private module (omitting `start`), and `step.log` (50.07 s, ~1.57 GB max RSS) ran concurrently with other modes. Wait for isolated `bindcost.sh` full-bind wall/CPU/RSS data. Residual duplication persists: `loops.py` still compiles two copies of portable/induction machinery (`ElmLoop`, `FirLoop`), and `Four.lean` still needs 7.2M heartbeats.

**Challenging Rust & Practical Improvement**
Trail has no shipping Rust, and typed Ibex3 does different work. Integrated K trails inlined two-step Rust by 0.8–1.6%, paying `_elm_charge`/`_elm_feed`/`_elm_fare` call boundaries and a static batch window. To beat optimized Rust with identical edit-log and ownership guarantees: (1) fuse `feed` and `fare` (or accumulate `fare` incrementally) to remove the call boundary and second pass, using `Fragment.install` on the fused loop; (2) reopen the batch window (`i + min(len-i, cap-n)`) after cancellations free capacity, comparing K and Rust fairly on cancellation-heavy inputs.
