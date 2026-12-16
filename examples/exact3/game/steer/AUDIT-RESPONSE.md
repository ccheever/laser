# Audit response for game/steer

## Update 7 independent audit

The audit found no incorrect answers. The [full check](evidence.json) ran with Laser `3214567e` and rustc 1.100.1 (20ddd0171 2026-11-25). It passed 302 cases per execution path and rejected 50 fixed changes. The fixed mutation results include SD case 105, SA case 122. Case numbers start at one.

### F-4 · Yaw fallback and planar turning

The collector extracts the pinned Rust look_3d function. It compares all four result words for previous and new headings on either side of the threshold and exactly on it. The squared component for `0x358637bd` is exactly `0x2b8cbccc`. With a vertical new direction, equality preserves zero yaw. SD now fails replay. The [public probe](oracle/look_tie.rs) additionally reaches that exact prior direction through a quaternion and calls arrive in both Rust and the overlay. SA now fails the XY quarter-turn vector with a northward target, bracketed by the adjacent rates. SB and SC already failed replay. The 600-tick native and Wasm digests remain independent checks.

### F-3 · Who orders the checks

The [behaviours row](coverage.csv) now states that Rust calls the validation predicates in source order. K evaluates the predicates, computes steering and supplies the refusal decisions. The [overlay installer](oracle/adapter/install.py) retains the prefix before direct. Typed panic delivery remains a Rust boundary.

### F-2 · Shared provider drift

The [game manifest](oracle/game.json) covers every file in vendor/game, including the refreshed shader_fns.lsrk from game/math. The check compares the file inventory and SHA-256 values in detached copies, plus every provider byte in a full checkout. Substituting the old shader file on either side failed the check in separate negative controls. The base copies match snapshot 007. The steer library and expander both use the game/math target tie constant. The expander regenerated the committed definitions byte for byte.

### Audit evidence and earlier F-D

The [sample manifest](oracle/sweeps.json) binds 40 new trials to the compiler pin, joined sources, imports, all vendor files, scripts, private tests, vectors and result ledgers. The fast and full commands operate in the mutated copy. Replay refused 38 trials. The [equivalence table](mutation-survivors.tsv) accounts for the other 2. No timeout counted. Earlier pins remain historical. The [source gate](oracle/adapter/witness.py) refused 29 omitted calls and the [substitution control](oracle/adapter/substitutions.py) refused 29 Rust-answer candidates before compilation. The positive native tests entered all 28 distinct targets. The separately compiled bypass failed 14 Rust tests.

## Prior rounds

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

That round used base snapshot 006, including the decimal records used by the number module. The check verifies every byte against the latest snapshot in a checkout. Detached mutation copies check a committed hash manifest. The check prints the matching version and refuses drift.

### F7. Host counts and adapter bypass

`oracle/adapter/run.py` runs the original local suite and compares its measured pass and ignore counts with the K overlay. No host count is pinned. Bypassing `st_direct` caused 14 Rust tests to fail. The control requires an actual test failure and restores the source before running the unchanged suites. Compile failures do not qualify.
