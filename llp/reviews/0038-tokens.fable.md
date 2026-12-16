# LLP 0038, resolving tokens across windows — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the preliminary research, implementation and first comparison. Dispositions are in LLP 0038.
**Input:** Laser-Tokens.iLwx9e/panel/port.txt, SHA-256 6457a1cac55520211ff90e950cdad6c3e3a165f0bf6f05d08179ebc138e73434

**Verdict:** retain as a research example, leave Exact3 on Rust, and propose no language sub-RFC now. Reading the code, I found no correctness or ownership defect: `due()` runs exactly once per scalar, `previous` comes from the store at both boundary kinds, scratch stays in a synchronous frame, and `strict` never runs under a K frame.

**1. The table disfavours the draft's "cost of a call" hypothesis (inference).**
- **Shared cost:** back-computed ascii tokens are shipping ≈12.0 µs, matched ≈22.1 µs, K 27.96 µs. About 63% of the regression is already in the pure-Rust packed arm (pack, 16-byte `source` copy, second pass, `materialize`).
- **K-only residual:** it is ≈0.71 ns/scalar on ascii (256 calls) and ≈0.74 on label (~73 scalars, 12 calls, ≈54 ns total), and ≤0.66 on corpus. A per-call cost would make label much worse per scalar, so the gap looks per-element.
- **Confirm:** sweep `INPUTS` (8/32/128) and diff the `resolve` loop disassembly.

**2. The Rust control is matched for `resolve` but not for `decide` or the boundary (labeling defect).**
- **Algorithm:** `packed::decide` has no HL or ZW-history letter path, routes ZW through the general path, and computes history after `allows`. Both pass, but the rules/css/job "Matched" columns mix language with algorithm.
- **Boundary:** the control returns an always-`Ok` `Result` in-crate, so `expect` folds away.
- **Add:** matched Rust behind `#[inline(never)] extern "C"`, and K with cross-language LTO.

**3. Suspension and timing evidence is narrower than stated (gap, not defect).**
- **Phases:** the token test always starts at step 0 with ≤644 scalars (1,028 in the marks case). Suspension happens only at window index 31 (scalar 255) and index 0 (511, 767, 1023).
- **Indices 1–30:** these are reached only through CSS dump seeds 1, 139 and 254, where callback offsets are not compared.
- **Count:** half of the 1,216 comparisons are unscheduled, with trivially empty history.
- **Fix:** sweep the start step 0..=255 in `run`, and add a mutant that forgets `paid`.
- **Isolated timing:** `measured_tokens` uses default `Work`, so the token rows never time `Parts`, `paid` or checkpoints.
- **Anomaly:** corpus css vs prior K is −4.8 [−6.2, −1.1] despite added token work. Either the synchronous inner loop helps the scheduled path, or it is cross-binary layout bias that the same-binary repeat cannot see. Shipping and prior K token columns (same tokenizer, two binaries) agree within ~2 points, which mildly favours the first.
- **Add:** a scheduled token op and a relinked-binary arm.

**4. Representation hazards are undercounted (ergonomics; no defect found).**
- **Bit overloading:** bit 7 has four meanings (`EAST`, `NUMERIC`, `CONTEXT`, `REPLACE`) and bit 6 has two, not the "two meanings of bit 7" the draft records.
- **Cross-layout compares:** `letter(c: right)` and `flags==right` deliberately compare whole words across layouts. `resolve` output would typecheck as a `decide` descriptor, with `REPLACE` read as `EAST`.
- **Class numbering:** it is hand-synced across the K constants, `CLASSES` and `codes.rs`, and only `CLASSES` against the enum is asserted. Generate all three from one table.
- **Sub-RFC:** record typed packed words as a candidate, but wait for a second port to show the same confusion.

**Faster K with guarantees intact (all hypotheses):**
- **Drop `source`:** carry `ch` in word bits 8–28 and rebuild offsets from `len_utf8`, removing the 512-byte array. This helps both arms.
- **Cross-language LTO:** lets `resolve` inline into the adapter; the proofs are unaffected.
- **Fuel:** if `fuel` charges per iteration, charge `words.len` once at entry. The draft does not say whether "zero checks" covers fuel.
- **Branchless resolve:** replace the if-chain with a 128-entry lookup and u64 class-set masks.
- **Infallible wrapper:** with `no_trap` certified, drop the `Result`. `expect("K token window")` is a new panic site inside a poll.

The draft's own conclusion holds: marks job excludes zero against both prior K (+3.1 [+1.7, +4.9]) and matched Rust (+2.1 [+1.3, +4.3]), so there is no parity.
