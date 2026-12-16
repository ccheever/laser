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
