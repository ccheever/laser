# game/web/store in Laser K

The caller owns the mutable web session, its pending releases and its diagnostic buffer. The K protocol orders a shared-session request before a single publication. No session is retained across calls.

## Interface

| Rust item | K counterpart or boundary | State and effects |
|---|---|---|
| resume_live | gws_resume | Session handles held input and restored rules. K selects request, publication and returned status. |
| export! | gws_resume | Rust declares the downstream ABI symbol. |
| web | game/web/session.lsrk and exports.lsrk | Web dependency owns Session operations and symbol macros. |

## Reproduction

Set RUST_TREE to the pinned Exact3 root and use the coordinator environment for LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR. Run `./check.sh` or `./check.sh bench`. See coverage.csv for verified scope.

## Audit trail

Use the pinned rustc and export K_PIN and EXACT3_PIN. Cargo runs offline and locked. The default check writes evidence.json under `$CARGO_TARGET_DIR/tiny/store`. Use `./check.sh build` for the main K library without a Rust tree. The benchmark writes bench.txt in the same target directory. Round zero warms up. The rotating controls and K run share one RSS peak.

12 K cases passed on each of optimized native, ASan/UBSan, Pilot and Wasm (12 vectors). Lean approved 1 of 1 sites, leaving 0 residual checks. The check rejected 3 directed Wasm edits.

The native sensitivity check verified 2 controls in oracle/entries.txt. Each generated control binary selects a single change per process. Perturbing the K result must change the comparison. The Rust substitute must restore agreement. This measures the listed local sites and excludes upstream implementation calls.

The separate seed 1 sweeps rejected 13 of 13 mutations. See AUDIT-RESPONSE.md for the verified inputs and test categories. The shared driver is in game/web/store/oracle. To repeat the main sweep, export TINY_DRIVER as the absolute path of that run.py. Use `kmutate store.lsrk --root . --fast './check.sh mutant' --run './check.sh replay' --max 40 --seed 1 --jobs 1`.

Scaffolding includes 32 local Rust adapter lines, 48 other harness and benchmark lines, 120 K test and vector lines, and 4 shell lines. The shared harness adds 527 lines counted once under game/web/store. These and generated bindings are excluded from implementation counts.
