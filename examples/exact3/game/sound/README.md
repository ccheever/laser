# exact-game-sound in Laser K

| Rust API | K interface | Ownership |
|---|---|---|
| Sound, new, reader | snd_init, snd_reader | One producer owns a reader handle, bank bytes and cursor words. Session owns the reader identity |
| sounds, output | snd_copy | K fills an output loan. The adapter retains the published Vec |
| open, close | snd_open, snd_close | Producer owns rate, restart flag and stream lifetime |
| take, counts, ledger | snd_take, snd_entry, snd_accept, snd_finish | K owns history, counters, ordering and cursor transitions. Session lends entries. Audio supplies commands, ledger storage, stream and codec |

Run `./check.sh` with LASER, LASER_LEAN_CHECK, RUST_TREE, CARGO_TARGET_DIR
and LASER_CACHE_DIR set. The test overlay uses exact-game-audio-player.
Run `./check.sh bench` for six alternating optimized pairs measuring bank publication
with matching checksums and process peak RSS. Compare medians descriptively.
See coverage.csv for implementation status. A trap discards unpublished work.
