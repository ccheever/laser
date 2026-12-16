# LLP 0035 layout graph review — Fable via Claude CLI (fable, Anthropic plan)

**Date:** 2026-12-12
**Method:** Independent read-only review. Independent packet with the research, proposals, compiler diff, port, prior results and new workload counts. No reviewer saw a peer response.
**Input:** Laser-Settle.6hqxyU/panel/stride.txt, SHA-256 d63aeb43b0f8c4e6f30715f5b8f0986f25ce595ddf87ad24d20a65a4ddb7ea3f
**Redacted:** No substantive redactions. Trailing whitespace normalized.

The Lean rule itself reads sound: exact integer bounds on both sides, children checked separately, standard axioms only. I do not ratify the experiment, and nothing below is a measured result.

**1. Must fix: native lowering and approval drift are untested.**
- The new test checks only `verify` exit codes. Nothing compiles and runs a `*` whose check was elided, and the theorem stops at IR.
- Add sanitized native differentials at the boundary constants against a mask-off build, including narrow types, i64, negative constants and negative ranges.
- Diff the approved-site mask old to new across the corpus. The patch reroutes every Add/Sub goal through `linearize_exact(e)`, and the new `[(x, sx)]` arm may pre-empt later handling when its derivation fails.
- The graph dropped 20 emitted checks; the standalone module explains 18.

**2. Must fix: the object cache can outlive the mask.**
- The key is still `v5` over compiler version, post-verify IR hash and flags, with no checker identity.
- A hit accepts `obj_path.exists()` and reports elision counts from the trace (`unwrap_or(0)`) beside a fresh mask.
- Unless the normalized hash encodes every applied elision, a warm hit can link an object with more elisions than today's mask allows, or time old K as new.
- Key on a mask digest and checker hash, and re-hash the blob.
- Test warm hits with a changed private body and a swapped checker; the new test isolates its cache and covers neither.

**3. Must fix before the run: the oracle barely covers what changed.**
- `trace/index.csv` shows `self=0` everywhere, widths one and two only, and empty traces for edges and insert.
- Replay therefore exercises only the fast paths; fallback and error order rest on `model.rs`.
- Its 95,550 enumerated cases give every non-head row one shared `(count, tickets)` and make head-ID rows exact head copies. Inconsistent snapshots come from two handwritten vectors, a `NONE` child from one.
- Enumerate independent per-row snapshots at small widths and require exact status equality with the prior implementation.
- Treat edges and insert as negative controls.

**4. Adoption-only: the rule is too timid to beat Rust.**
- **Small gain:** the old checker already approved 42 of 45 sites on the new source. The rule buys three and still needs a hand-written `at>last` compare per iteration.
- **Product facts:** checked `*` either traps or yields the exact product, so `at = 3*i` could enter linearization under its own lemma. Counted loops then need no guards.
- **Postconditions:** the logs show `certified_ens=[]`. Certified `ensures` on `plan_tickets` would remove `apply_tickets`' revalidation and its ignored boolean. In `complete`, that boolean would report success after the queue commit if it ever failed.
- **Rust comparison:** release Rust does not check overflow, so elision reaches parity at best. The guarantee-equivalent control is checked Rust.
- **Where the gap is:** burst and mixed are all one-row retirements. Prior standalone K was no slower than opaque Rust there, so that gap likely sits outside planning.
- **Route to a win:** fewer crossings (a batched drain), statically discharged fuel for constant-bounded loops, and fixed-width entries.
