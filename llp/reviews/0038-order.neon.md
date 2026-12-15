# LLP 0038, Ordering bidirectional lines — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the port, LLP 0038 addition, draft 0038.005 and initial paired results. Subsequent corrections and measurements are in LLP 0038.
**Input:** Laser-Order.s0KUqf/panel/order.txt, SHA-256 661a1b889992d283286ce8d7c1eb86bf38fdb40dffc62d4e98040d224f732e79

**Recommendation: Revise** the LLP 0038 draft and benchmark suite (keep the Exact3 port strictly experimental; do not replace shipping Rust). **Proceed** with draft 0038.005’s bounded verifier trial.

### Material Defects & Actionable Tests
1. **Broken `one` vs `single` control (surprising finding):** `coverage.csv` shows `one` makes identical K call counts to `layout`/`full` across all 12 inputs (e.g., `rtl`: 24 calls for 489 credits), proving `Budget::new(1)` does not limit `Phase::Visual` to one credit per call. That explains why K beats `single` by 5–15% even on `one`. Meanwhile, true one-credit K (`single`) is 3–7× slower than batched K in `section` and 4–16% slower in `layout`.
   *Test:* Assert `calls == credits` under `Budget::new(1)` (or clarify Exact3’s budget-unit granularity) and fix `one` before citing one-credit latency.
2. **Coverage gaps:** `compact_hyphens` is 0 across `coverage.csv`, leaving the eager full-table path unmeasured. `LineWalk::Wide` is tested only for construction, not `advance()` step-parity.
   *Test:* Add a compact-hyphen workload and a `Wide` `advance()` oracle test.
3. **Confounded `section` baseline & parity failure:** `section` compares batched K returning an unconsumed, unexpanded `LineTable` (with an identity fast path) against unbatched `ship` allocating two `Vec`s—overstating K’s 20–77% win. On apples-to-apples `public`, K regresses +17.5% on `hyphen` (up to +49 allocs, +96B peak) from staging plus `expand()`. On `layout`/`one`/`full`, K is 5–16% slower than `ship` on 4–6/12 inputs (mostly inherited from `prior`, plus +48B `LineJob`), and open vs `prior` (0/12 faster). Replacement parity is not met.

### Correctness, Ownership, Safety & Ergonomics
- **Correctness & pause/resume:** `reset_order` and `order_line` match `shipping.rs`’s phase/seek semantics across 1,024 randomized cases (371,512 steps).
- **Ownership & refusal:** `advance` poisons `state.phase = ORDER_DONE` before FFI and panics on `paid == 0`. `reset_order` can mutate `words` before refusing, so discarding the job is mandatory.
- **Safety claims:** Appropriately bounded—Lean certifies `no_trap`/`no_alloc` (309/309 sites), not permutation or Unicode correctness; `alias.c` verifies overlap rejection.
- **Ergonomics:** `facets`/`certify` and record shorthand are clean, but proof friction forced splitting `reset_order`/`order_line`, nesting `else: if`, manual bitpacking, and redundant inner-loop guards (`at>=size`, `offset==0`, `right==0`).

### Equivalent Rust & Speeding Up K
Surprisingly, K beats `abi` (FFI Rust) by 4–11% on 11/12 `section` inputs, but loses 30–36% to inlined `aligned` on the three tiny `identity` workloads (FFI overhead). To speed up K without weakening guarantees: (1) handle `ORDER_IDENTITY` in Rust; (2) merge `reset_order` and `order_line` to halve FFI calls on short lines (`hyphen`: 98 calls/49 lines); (3) propagate invariants to drop redundant loop guards; (4) avoid eager full-table allocation for compact hyphens and `public`’s double-allocation.

### Verifier Trial (0038.005)
Worth pursuing now as a bounded diagnostic. `witness.txt` confirms both loop producers test only `saved_cont_hyps[0]`’s certificate across all continue paths, causing `order.lsrk.in`’s ergonomics and split-phase overhead. Since differing hypothesis layouts may still defeat shared certificates, instrument first before changing witness formats.
