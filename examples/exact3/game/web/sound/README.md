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
| sound_output, sound_output_len | gwn_abi_len, gwn_length | Sound lends batch bytes. |
| sound_count | gwn_count | K checks the index and selects the sentinel. |
| sound_keys, sound_keys_len | gwn_ledger, gwn_words | Ledger owns key storage. |
| sound_hold, sound_rewind, sound_confirm | gwn_hold, gwn_rewind, gwn_confirm | Session performs checkpoint, restoration or delivery. |

## Reproduction

Set RUST_TREE to the pinned Exact3 root and use the coordinator environment for LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR. Run `./check.sh` or `./check.sh bench`. See coverage.csv for verified scope.

## Audit trail

Use the pinned rustc and export K_PIN and EXACT3_PIN. Cargo runs offline and locked. The default check writes evidence.json under `$CARGO_TARGET_DIR/tiny/sound`. The committed file is the recorded run. The shared driver is in game/web/store/oracle. Use `./check.sh build` for the main K library without a Rust tree. The benchmark writes bench.txt in the same target directory. Round zero warms up. The rotating controls and K run share one RSS peak.

7 tests passed on each of optimized native, ASan/UBSan, Pilot and Wasm. Lean approved 16 of 53 sites, leaving 37 residual checks. The driver rejected 9 directed Wasm edits.

The native adapter controls cover 8 entries in oracle/entries.txt. The generator instruments calls in the local adapter sources and checks the list against that manifest. Each control build contains isolated alternatives selected one at a time in fresh processes. Perturbing the K result must change the comparison. Replacing the perturbed output with the Rust answer must then pass output comparison and fail that sensitivity requirement. These counts exclude calls wholly owned by upstream dependencies.

The separate seed 1 sweeps rejected 8 of 8 mutations. See oracle/mutation-inputs.json for the pin, inputs and counts. Set TINY_DRIVER to the absolute path of game/web/store/oracle/run.py under examples/exact3 and export it. From this directory repeat the main sweep with `kmutate sound.lsrk --root . --run './check.sh mutant' --seed 1 --max 8`.

Scaffolding includes 65 local Rust adapter lines, 108 other harness and benchmark lines, 677 K test and vector lines, and 4 shell lines. The shared harness adds 447 lines counted once under game/web/store. These and generated bindings are excluded from implementation counts.
