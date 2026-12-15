# exact-game-sound in Laser K

| Rust API | K interface | Ownership |
|---|---|---|
| Sound, new, reader | snd_init, snd_reader | One producer owns a reader handle, bank bytes and cursor words. Session owns the reader identity |
| sounds, output | snd_copy | K fills an output loan. The adapter retains the published Vec |
| open, close | snd_open, snd_close | Producer owns rate, restart flag and stream lifetime |
| take, counts, ledger | snd_take, snd_entry, snd_accept, snd_record, snd_begin, snd_room, snd_batch, snd_finish | K owns history, counters, ordering and cursor transitions. Session lends entries. Audio supplies commands, ledger storage, stream and codec |

Run `./check.sh` with LASER, LASER_LEAN_CHECK, RUST_TREE, CARGO_TARGET_DIR
and LASER_CACHE_DIR set. The test overlay uses exact-game-audio-player.
Run `./check.sh bench` for six alternating optimized pairs measuring bank publication
with matching checksums and process peak RSS. Compare medians descriptively.
See coverage.csv for implementation status. A trap discards unpublished work.

The producer stores ten words, six public counters, nine audio stream words
and a resizable placed-entity loan. Restart clears the ledger and replaces
that loan. Close releases it. The adapter translates audio command fields,
retains the public Ledger and delegates external encoding and look queries.
Session owns the Reader. Its slot is private to the producer.

## Reproduction

Scaffolding has 437 harness lines (check.sh, Python, JS, Rust
observers, benchmark and K test helpers) and 173 Rust adapter lines.
The vector transcript, vendor code, generated bindings and data files are
excluded from both counts. None of the scaffolding counts as ported code.

The joined implementation follows `modules` and uses reachable declarations
from unchanged vendor sources. Set RUST_TREE to the reference checkout and
use its pinned rustc. Supply LASER_COMMIT when the compiler has no adjacent
Git checkout or KPORT pin file. `./check.sh` verifies and builds native and
Wasm, compares fresh stock and adapter vectors, runs laser test and Node,
rejects the edits in oracle/mutations.tsv, then tests an isolated Cargo
overlay. The committed transcript is checked, never overwritten by default.

To repeat the independent scan for each file in `modules`, use
`kmutate FILE.lsrk --root . --run './check.sh replay'` in that environment.
Replay builds the K tests and committed transcript for Node without Cargo.
See oracle/km.tsv for scan results and research.md for follow-up tests.
