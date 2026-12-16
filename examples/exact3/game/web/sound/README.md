# game/web/sound in Laser K

One Sound per successful creation. The web session owns its reader identity, confirmation and checkpoint. Sound owns the current delivery batch, history, counters and ledger. Borrowed pointers expire on mutation.

## Interface

| Rust item | K counterpart or boundary | State and effects |
|---|---|---|
| Sound | game/sound/encoder.lsrk, stream.lsrk | Producer dependency owns deliveries. |
| take_from, sound_take | gwn_take | K orders reader acquisition, delivery and completion. Session retains a refusal. |
| sound_calls!, export!, rollback! | gwn_* | Rust expands the downstream symbol declarations. |
| sound_new | gwn_admit | K requires a visible world before allocation. |
| sound_sounds, sound_open, sound_close | snd_copy, snd_open, snd_close | Sound lends output and session state. |
| sound_output, sound_output_len | gwn_length | Sound lends batch bytes. |
| sound_count | gwn_count | K checks the index and selects the sentinel. |
| sound_keys, sound_keys_len | gwn_words | Ledger owns key storage. |
| sound_hold, sound_rewind, sound_confirm | gwn_hold, gwn_rewind, gwn_confirm | Session performs checkpoint, restoration or delivery. |

## Reproduction

Set RUST_TREE to the pinned Exact3 root and use the coordinator environment for LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR. Run `./check.sh` or `./check.sh bench`. See coverage.csv for verified scope.

## Audit trail

Run from this directory with the pinned rustc and K_PIN and EXACT3_PIN exported. The shared driver in game/web/store/oracle uses offline locked Cargo. The default check writes evidence.json to `$CARGO_TARGET_DIR/tiny/sound/`. The file here is the recorded run. Use `./check.sh build` for the standalone K builds without a Rust tree. The bench command writes bench.txt beside the new evidence. Round zero warms up. Each later round compares two Rust timings with one K timing and checks the sum. RSS is a combined peak.

6 cases passed on optimized native, ASan/UBSan, Pilot and Wasm. Lean approved 14 of 50 sites with 36 residual. The default check refused 9 directed Wasm edits. The separate seed 1 kmutate run refused 8 of 8 edits. See oracle/mutations.tsv for outcomes.

To repeat the separate campaign, set TINY_DRIVER to the absolute path of game/web/store/oracle/run.py under examples/exact3 and export it before running the command. The driver compares each temporary copy with the committed answers in Wasm.

`kmutate sound.lsrk --root . --run './check.sh mutant' --seed 1 --max 8`

Scaffolding comprises 65 local Rust adapter lines, 78 other local harness and benchmark lines, 654 generated K vector lines and 4 check script lines. The shared runner, Wasm replay and timing loop add 271 lines counted once under game/web/store. These and generated ABI bindings receive no implementation credit.
