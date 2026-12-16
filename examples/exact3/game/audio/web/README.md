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
