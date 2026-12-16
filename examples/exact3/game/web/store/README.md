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

Run from this directory with the pinned rustc and K_PIN and EXACT3_PIN exported. The shared driver in game/web/store/oracle uses offline locked Cargo. The default check writes evidence.json to `$CARGO_TARGET_DIR/tiny/store/`. The file here is the recorded run. Use `./check.sh build` for the standalone K builds without a Rust tree. The bench command writes bench.txt beside the new evidence. Round zero warms up. Each later round compares two Rust timings with one K timing and checks the sum. RSS is a combined peak.

12 cases passed on optimized native, ASan/UBSan, Pilot and Wasm. Lean approved 1 of 1 sites with 0 residual. The default check refused 3 directed Wasm edits. The separate seed 1 kmutate run refused 13 of 13 edits. See oracle/mutations.tsv for outcomes.

To repeat the separate campaign, set TINY_DRIVER to the absolute path of game/web/store/oracle/run.py under examples/exact3 and export it before running the command. The driver compares each temporary copy with the committed answers in Wasm.

`kmutate store.lsrk --root . --run './check.sh mutant' --seed 1 --max 40`

Scaffolding comprises 30 local Rust adapter lines, 48 other local harness and benchmark lines, 120 generated K vector lines and 4 check script lines. The shared runner, Wasm replay and timing loop add 271 lines counted once under game/web/store. These and generated ABI bindings receive no implementation credit.
