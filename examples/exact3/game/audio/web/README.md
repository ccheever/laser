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

Use the pinned rustc and export K_PIN and EXACT3_PIN. Cargo runs offline and locked. The default check writes evidence.json under `$CARGO_TARGET_DIR/tiny/web`. Use `./check.sh build` for the main K library without a Rust tree. The benchmark writes bench.txt in the same target directory. Round zero warms up. The rotating controls and K run share one RSS peak.

14 K cases passed on each of optimized native, ASan/UBSan, Pilot and Wasm (14 vectors). Lean approved 6 of 8 sites, leaving 2 residual checks. The check rejected 8 directed Wasm edits.

The native sensitivity check verified 18 controls in oracle/entries.txt. Each generated control binary selects a single change per process. Perturbing the K result must change the comparison. The Rust substitute must restore agreement. This measures the listed local sites and excludes upstream implementation calls.

The separate seed 1 sweeps rejected 6 of 8 mutations. See AUDIT-RESPONSE.md for the verified inputs and test categories. The shared driver is in game/web/store/oracle. To repeat the main sweep, export TINY_DRIVER as the absolute path of that run.py. Use `kmutate web.lsrk --root . --fast './check.sh mutant' --run './check.sh replay' --max 8 --seed 1 --jobs 1`. See mutation-survivors.tsv for equivalent edits.

Scaffolding includes 47 local Rust adapter lines, 106 other harness and benchmark lines, 1798 K test and vector lines, and 4 shell lines. The shared harness adds 527 lines counted once under game/web/store. These and generated bindings are excluded from implementation counts.
