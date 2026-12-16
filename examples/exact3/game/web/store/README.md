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

Use the pinned rustc and export K_PIN and EXACT3_PIN. Cargo runs offline and locked. The default check writes evidence.json under `$CARGO_TARGET_DIR/tiny/store`. The committed file is the recorded run. The shared driver is in game/web/store/oracle. Use `./check.sh build` for the main K library without a Rust tree. The benchmark writes bench.txt in the same target directory. Round zero warms up. The rotating controls and K run share one RSS peak.

12 tests passed on each of optimized native, ASan/UBSan, Pilot and Wasm. Lean approved 1 of 1 sites, leaving 0 residual checks. The driver rejected 3 directed Wasm edits.

The native adapter controls cover 1 entries in oracle/entries.txt. The generator instruments calls in the local adapter sources and checks the list against that manifest. Each control build contains isolated alternatives selected one at a time in fresh processes. Perturbing the K result must change the comparison. Replacing the perturbed output with the Rust answer must then pass output comparison and fail that sensitivity requirement. These counts exclude calls wholly owned by upstream dependencies.

The separate seed 1 sweeps rejected 13 of 13 mutations. See oracle/mutation-inputs.json for the pin, inputs and counts. Set TINY_DRIVER to the absolute path of game/web/store/oracle/run.py under examples/exact3 and export it. From this directory repeat the main sweep with `kmutate store.lsrk --root . --run './check.sh mutant' --seed 1 --max 40`.

Scaffolding includes 30 local Rust adapter lines, 48 other harness and benchmark lines, 120 K test and vector lines, and 4 shell lines. The shared harness adds 447 lines counted once under game/web/store. These and generated bindings are excluded from implementation counts.
