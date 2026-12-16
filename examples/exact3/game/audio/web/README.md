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
| player_keys, player_keys_len | gaw_words | Ledger owns word storage until mutation. |
| player_message, player_message_len | gaw_length | Receipt owns bytes. |
| mixer, mixer_plain | gaw_mixer, gaw_plain | Compile-time choices for filtered and plain banks. |

## Reproduction

Set RUST_TREE to the pinned Exact3 root and use the coordinator environment for LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR. Run `./check.sh` or `./check.sh bench`. See coverage.csv for verified scope.

The two policies are gaw_mixer and gaw_plain. They use the same ply_bank operation. Rust expands the player_open symbol and dispatches the tag from K. The separate vector files cover one expansion each.

## Audit trail

Run from this directory with the pinned rustc and K_PIN and EXACT3_PIN exported. The shared driver in game/web/store/oracle uses offline locked Cargo. The default check writes evidence.json to `$CARGO_TARGET_DIR/tiny/web/`. The file here is the recorded run. Use `./check.sh build` for the standalone K builds without a Rust tree. The bench command writes bench.txt beside the new evidence. Round zero warms up. Each later round compares two Rust timings with one K timing and checks the sum. RSS is a combined peak.

12 cases passed on optimized native, ASan/UBSan, Pilot and Wasm. Lean approved 4 of 5 sites with 1 residual. The default check refused 8 directed Wasm edits. The separate seed 1 kmutate run refused 5 of 8 edits. See oracle/mutations.tsv for outcomes. Equivalent survivors are explained in mutation-survivors.tsv.

To repeat the separate campaign, set TINY_DRIVER to the absolute path of game/web/store/oracle/run.py under examples/exact3 and export it before running the command. The driver compares each temporary copy with the committed answers in Wasm.

`kmutate web.lsrk --root . --run './check.sh mutant' --seed 1 --max 8`

Scaffolding comprises 47 local Rust adapter lines, 76 other local harness and benchmark lines, 1752 generated K vector lines and 4 check script lines. The shared runner, Wasm replay and timing loop add 271 lines counted once under game/web/store. These and generated ABI bindings receive no implementation credit.
