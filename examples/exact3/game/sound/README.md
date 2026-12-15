# exact-game-sound in Laser K

| Rust API | K interface | Ownership |
|---|---|---|
| Sound, new, reader | snd_init, snd_reader | One producer owns a reader handle, bank bytes and cursor words. Session owns the reader identity |
| sounds, output | snd_copy | K fills an output loan. The adapter retains the published Vec |
| open, close | snd_open, snd_close | Producer owns rate, restart flag and stream lifetime |
| take, counts, ledger | snd_take, snd_entry, snd_accept, snd_record, snd_begin, snd_room, snd_batch, snd_finish | K owns history, counters, ordering and cursor transitions. Session lends entries. Audio supplies commands, ledger storage, stream and codec |

The test overlay uses exact-game-audio-player.
Run `./check.sh bench` for six alternating optimized pairs measuring bank publication
with matching checksums and process peak RSS. Compare medians descriptively.
See coverage.csv for implementation status. A trap discards unpublished work.

The producer stores ten words, six public counters, nine audio stream words
and a resizable placed-entity loan. Restart clears the ledger and replaces
that loan. Close releases it. The adapter translates audio command fields,
retains the public Ledger and delegates external encoding and look queries.
Session owns the Reader. Its slot is private to the producer.

## Reproduction

The recorded run used Laser `9d7587d8ff26367b49c573e7b913cfbdd79e2d64`,
Exact3 `fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f` and
`rustc 1.100.1 (20ddd0171 2026-11-25)`.

Scaffolding has 639 harness lines (check.sh, Python, JS, Rust
observers, benchmark and K test helpers) and 173 Rust adapter lines.
The vector transcript, vendor code, generated bindings and data files are
excluded from both counts. None of the scaffolding counts as ported code.

The joined implementation follows `modules` and uses reachable declarations
from unchanged vendor sources. Set LASER, LASER_LEAN_CHECK, K_PIN (or
LASER_PIN) and EXACT3_PIN from the pinned environment. Supply the reference
in RUST_TREE or EXACT3_BASE and select its Rust toolchain. The check uses
Cargo's reported library paths and runs Cargo offline with its lock file.
CARGO_TARGET_DIR and LASER_CACHE_DIR can point at existing build caches.
Without them the check uses fresh scratch directories.

`./check.sh` prints its scratch directory first. It writes evidence.json
there. `./check.sh bench` writes bench.csv there. Neither changes tracked
files. The full run verifies both targets, compares fresh stock and adapter
answers with oracle/vectors.txt, runs laser test and Node, checks the
faults in oracle/mutations.tsv and tests a temporary Cargo overlay.
A separate diagnostic build traces function entries in the generated C
during the replay. It observed all 13 local K implementation functions.
The Rust overlay uses the original uninstrumented library. The vector
observers separately record successful calls in scratch bindings. Every
entry listed in oracle/config.json must be reached. A second run per
entry returns a default before calling K. The check requires a changed
answer or a failed observer except for the documented neutral cases in
oracle/config.json. Substitution changed 11 of 13 outcomes.
See `adapter_controls` for these results and `result_faults` for separate
corruptions after a completed call. The check disables release LTO so
standalone Rust observers can link the Cargo libraries. Floating point
results compare NaNs by class and all other values by bits, including
signed zeros. Packed data keeps its original bytes.

`./check.sh k-only` verifies and builds both targets and runs the three
test arms and Wasm from committed K with no Rust tree or Cargo. To repeat
the fault scan on each file in `modules`, run
`kmutate FILE.lsrk --root . --run './check.sh replay' --timeout 300`.
Replay joins the K and committed answers in the current copy and runs
the Wasm tests in Node. See oracle/km.tsv for the individual outcomes.
