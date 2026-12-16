# game/audio/web in Laser K

The worklet retains a handle to one Player. Input and output loans expire on mutation or memory growth. Rust declares the raw ABI. Player owns decoding, queue, mixing, volume ramp, receipt and ledger.

## Interface

| Rust item | K counterpart or boundary | State and effects |
|---|---|---|
| Player | game/player/types.lsrk and player.lsrk | Player dependency owns the clock, counters and gain. |
| exports! and named shell arm | gaw_* | Rust emits symbols and owns foreign storage. |
| player_new, player_clock | gaw_held | K interprets held words. |
| player_input | gaw_resize | K preserves the prefix and zeroes new bytes. |
| player_open, player_push, player_render | gaw_mixer, gaw_plain and Player | K selects bank policy. Player consumes input and publishes planar samples. |
| player_pause, player_volume | gaw_pause, gaw_volume | K updates bits and translates failure. |
| player_count | gaw_count | K reads a bounded counter loan or returns the sentinel. |
| player_keys, player_keys_len | gaw_ledger, gaw_words | Ledger owns word storage until mutation. |
| player_message, player_message_len | gaw_abi_len, gaw_length | Receipt owns bytes. |
| mixer, mixer_plain | gaw_mixer, gaw_plain | Compile-time choices for filtered and plain banks. |

## Reproduction

Set RUST_TREE to the pinned Exact3 root and use the coordinator environment for LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR. Run `./check.sh` or `./check.sh bench`. See coverage.csv for verified scope.

The two policies are gaw_mixer and gaw_plain. They use the same ply_bank operation. Rust expands the player_open symbol and dispatches the tag from K. The separate vector files cover one expansion each.

## Audit trail

Use the pinned rustc and export K_PIN and EXACT3_PIN. Cargo runs offline and locked. The default check writes evidence.json under `$CARGO_TARGET_DIR/tiny/web`. The committed file is the recorded run. The shared driver is in game/web/store/oracle. Use `./check.sh build` for the main K library without a Rust tree. The benchmark writes bench.txt in the same target directory. Round zero warms up. The rotating controls and K run share one RSS peak.

14 tests passed on each of optimized native, ASan/UBSan, Pilot and Wasm. Lean approved 6 of 8 sites, leaving 2 residual checks. The driver rejected 8 directed Wasm edits.

The native adapter controls cover 18 entries in oracle/entries.txt. The generator instruments calls in the local adapter sources and checks the list against that manifest. Each control build contains isolated alternatives selected one at a time in fresh processes. Perturbing the K result must change the comparison. Replacing the perturbed output with the Rust answer must then pass output comparison and fail that sensitivity requirement. These counts exclude calls wholly owned by upstream dependencies.

The separate seed 1 sweeps rejected 6 of 8 mutations. See oracle/mutation-inputs.json for the pin, inputs and counts. Set TINY_DRIVER to the absolute path of game/web/store/oracle/run.py under examples/exact3 and export it. From this directory repeat the main sweep with `kmutate web.lsrk --root . --run './check.sh mutant' --seed 1 --max 8`. See mutation-survivors.tsv for equivalent edits.

Scaffolding includes 47 local Rust adapter lines, 106 other harness and benchmark lines, 1798 K test and vector lines, and 4 shell lines. The shared harness adds 447 lines counted once under game/web/store. These and generated bindings are excluded from implementation counts.
