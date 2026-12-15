# LLP 0038, Refitting a shaped line — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the refit port and Rust comparison. LLP 0038 records the outcomes.
**Input:** Laser-Refit.nYLaVh/panel/refit.txt, SHA-256 587384e1f694c105e7fb2a3a02bf1882458cd2eedf0241e00f8d3326c7eb7013

**Verdict: revise, then keep as an experiment; Rust stays in production. No distinct language experiment yet:** this caller is a pure six-scalar function with all ownership in Rust, so K's guarantees are barely exercised.

**Checked by reading.** K matches the pre-port loop on every path I traced, including the cursor asymmetry; trace totals and the 259,842 count reconcile. `noise.csv` and relink data were not supplied, so the classifications are unverified.

**Blockers to continuing**

1. `single` is under-reported. In the default link K trails ship, prior, aligned and call on `layout` and `one` (+6% to +19%, every interval above +3%); the prose mentions only `call`. That is 11–15 ns on a 173 ns line where the section test predicts 2 ns. Explain it or show the relink reversal.
2. `Attempt.index` duplicates `low`/`high` unseen by K, and `REFIT_WIN` ignores `step.index`. Assert it on every action.
3. The shipping loop repainted on a cache mismatch; the port panics, so `no_trap` only moves the trap to the host.

**Blockers to replacing Rust**

- No parity criterion exists. The rule defines faster, slower and open, and a 2 ns decision inside ±5% intervals is always open. Define a reachable equivalence margin.
- Section: K takes 2.5–3.4× the shipping logic's time.
- Cancellation covers first lines at budget 1 only, never after a switch.

**Model versus implementation.** Lean proves freshness, termination and single-slot saving for one list over naturals. Wrapping arithmetic, the `high` 0/1 encoding, NaN, cursor and `Line` ownership rest on tests alone; list disjointness is a comment.

**Rust controls**

- `aligned` is K's protocol transliterated and up to 2× slower than ship in section. Ship is the optimized control.
- `call` keeps Rust's ABI and same-crate interprocedural optimization, so "open" says little about the C boundary. Use `extern "C"` in a separate object.

**Ergonomics.** Four positional `u64`s are swappable at the Rust call site; `index` changes meaning by action; `REFIT_*` shares untyped `u32` values with `FIT_*`; `-%` turns a logic error into a silent wrong index.

**Letting K win**

- Cut paints, not nanoseconds; a paint costs about 1 µs. After the last choice fails, probe `n-2` first: `winner` drops from 22 paints to 15, `mixed` from 17 to 11. The Lean invariant needs only `lo < probe < hi`, so the guarantees carry over. Traces change, and Rust could copy it.
- Cross-language LTO inlining.
- Register-returned 16-byte `u32` record; infallible exports.
- Guard-discharged plain subtraction and a typed exported sum, once a second caller wants them.
