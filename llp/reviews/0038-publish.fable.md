# LLP 0038, Mixed paragraph output — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-ParagraphOutput.j9RjSz/panel/publish.txt, SHA-256 98753c37d1fd566e9b44b9a12eb883f1491b83cad1b39438f648ec195104535d

**Recommendation: revise.** Keep the storage and batched-charging redesign as an experiment, but do not adopt the K kernels: parity is not shown, and the data suggest the win is not K's. I read the files only and ran nothing.

**Correctness**
- **Bytes and class identity:** cell and row layouts round-trip, span ≤ 1024 fits above bit 19, and checkpoint bytes match shipping's cumulative count. Nothing shown ties `C as u8` to `left::CLASSES` at compile time, and the layouts are restated without shared constants across K, `publish.rs.in`, `matched.rs`, tests and `instrument.py`.
- **Removed controls:** the same six classes as `removed()`, keyed on original class. The class comes from plan cells until the last checkpoint and from `original` afterwards; nothing asserts they agree.
- **Accounting:** the total is n + count, and only `charge!` can wrap, since width + extra ≤ room. Polls and credit match shipping. The `suspend.sh` traces are identical whenever totals match, so they add little.
- **Cancellation and private state:** native buffers are locals of synchronous functions, so only `out` crosses an await and is dropped on cancel.
- **Release failures:** every `bad` return becomes a host panic, where shipping has no failure path. No test drives a reject branch.

**Measurements**
- **Aligned Rust:** K is slower in 23 of 24 section/levels rows (median +6% to +38%), and 9 intervals exclude zero. "Less consistent" understates this.
- **Attribution:** aligned shares the storage and scheduling, so the −57% to −62% against shipping comes from the host redesign, not K.
- **Prior K:** on public and scheduled, no row clears 3%. The probe excludes plan construction and runs unscheduled.
- **Unmeasured path:** when scheduled with sparse checkpoints, the half-balance rule makes about nine native calls per poll, each zeroing 1.5 KB.
- **Noise:** the duplicate-K column swings up to ±17% and excludes zero in 4 of 72 rows, so the 3% rule cannot be resolved.
- **Regressions:** short section is +58% and short levels +32%. Brackets and editor prepare are about +9% against shipping, with intervals excluding zero.
- **Provenance:** `speed.md` has no header, and `blocks.py` emits 18-pair rank intervals, not the five-pair survey described.
- **Memory:** the 15 B/scalar figure checks out (45/3, 15375/1025, 983040/65536), but only on public and scheduled with checkpoints. Prepare and full show zero against prior. The future is 1992 B against shipping's 1056, which is unmentioned, and the wide fallback is unmeasured.

**Beating optimized Rust**
- **Baseline:** parity should be against one fused safe loop writing final records with chunked charges. `matched.rs` inherits K's copy-and-decode shape.
- **Budget:** give `publish_mixed` a charge budget and return the consumed count, as `embed_levels` does. That removes the halving and the host's duplicate hit peek.
- **Narrower ABI:** drop `resolved`, base and strong class, which the host already holds. That removes a copy and two table decodes.
- **One plan:** have the reference path emit cells too, deleting `Plan::Wide`, `window` and its 16n reservation.
- **Loop shape:** accumulate validation and test once after the loop, and add a small-n path.

**Ergonomics and syntax**
- **Prover friction:** the per-iteration length re-checks and the `span>1020` and `extra>3` guards are dead code kept for the prover.
- **Wrapper inconsistency:** the `publish_levels` wrapper lacks the `#[inline]` that `publish_mixed` has.

**Test gaps**
- **Reject paths:** no test covers K's rejections or the host's response.
- **Checkpoint classes:** rows are tested only with L or R resolved classes.
- **Oracle:** the checkpoint comparison uses synthetic levels, not shipping's output.
- **Unit cancellation:** the test asserts completion only.
