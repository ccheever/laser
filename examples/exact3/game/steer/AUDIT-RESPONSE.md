# Audit response for game/steer

## F-A. Quarter-turn equality

The audit found no steering result mismatch. The digest already rejected SM3. Replay now checks 36 Rust results across arrive, pursue and evade, with four targets and three adjacent binary32 turn rates centered on a quarter turn. The fixed mutation changes `left<=angle` to `left<angle`. The SM4 equality cannot occur because a finite squared length has a square root strictly below the binary64 maximum. See [the equivalence table](mutation-survivors.tsv).

K now applies the pitch fault for runtime plane selection, counts returned and visited neighbours and performs the seeded scan's radius check, stable distance and index sorts, and truncation. Replay covers exact radii, one representable value on each side, equal distances, zero limits, shortened loans and counter overflow. Rust keeps the public const methods, spatial View and typed pose projection.

## F-D. Proving adapter substitution

The [reviewed manifest](oracle/adapter/entries.json) binds the exact installed text and ordered call sites for each replacement file. The integration driver verifies this before building. In a separate scratch copy, restoring `behaviours.rs` to its original Rust implementation stopped the integration stage with `ValueError: src/behaviours.rs: expected K calls`. The ordinary check rejects original files and all 30 single-call omissions in memory.

The integration-only native object records each imported entry in an atomic flag. Only positive runs contribute. All 27 distinct targets were observed. The check fails if any flag is missing. The [evidence](evidence.json) lists these under `integration.bindings`. This is entry coverage across the suites and supplemental probes. It does not establish branch coverage or show which caller reached a shared target. The existing `st_direct` bypass still caused 14 Rust test failures.

## Reproduction and scope

The archived run used Laser `9d7587d8` and `rustc 1.100.1 (20ddd0171 2026-11-25)` on macOS arm64. All 265 differential vectors and 25 private cases passed on optimized native, sanitizer, Pilot and Wasm. The gate detected all 45 fixed changes. The K overlay passed 65 default local tests and 25 in `exact-game-lantern-field`. The full [evidence](evidence.json) includes the commands, tool identities, counts and negative control.

Run `./check.sh` as described in the [README](README.md). Cargo supplies artifact paths through its JSON messages. K builds with `RUST_TREE` unset. This run did not exercise Linux x86-64. The [coverage table](coverage.csv) identifies remaining Rust work.

The [mutation sample](oracle/kmutate.tsv) covered all 8 implementation files. Of 320 seeded changes, the initial replay refused 314. Added tests cover 1 more and the other 5 have [equivalence arguments](mutation-survivors.tsv). The log keeps the original verdicts.

## Earlier audit

### Steering-specific checks

The audit confirmed the steering results and identified F5 and F7 here. The shared shader expander is now byte-identical to its provider, including the bounds-checked dynamic token comparison. The generated K definitions are committed and compared with expansion when the linker is available. `test_st_school_cancellation` additionally checks the heading cutoff, the next binary64 value above it and cancellation back to the original heading. The fixed suite mutates both decisions. The native and Wasm digest examples agree after 600 ticks.

The standalone join includes five generated math helpers from the provider. Steering does not call those helpers. The provider expander reproduces the committed definitions byte for byte. A separate [generated-file sample](oracle/generated-mutations.tsv) refused 40 changes using Wasm replay and a byte comparison with the fresh provider expansion. These are integrity checks and are excluded from the implementation totals below.

### F5. Shared base

All vendored base files now come from published snapshot 006, including the decimal records used by the number module. The check verifies every byte against the latest snapshot in a checkout. Detached mutation copies check a committed hash manifest. The check prints the matching version and refuses drift.

### F7. Host counts and adapter bypass

`oracle/adapter/run.py` runs the original local suite and compares its measured pass and ignore counts with the K overlay. No host count is pinned. Bypassing `st_direct` caused 14 Rust tests to fail. The control requires an actual test failure and restores the source before running the unchanged suites. Compile failures do not qualify.
