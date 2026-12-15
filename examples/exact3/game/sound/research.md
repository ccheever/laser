# Session traces

[observed] The bank, history and cursor groups match the Rust oracle. The ten takes
use an LCG seeded at 815 to vary tick counts. They include confirmed plays, stale
and replaced entries, a lost delivery count, open at zero with a live stream, close
and reopen. The Rust vector program also runs through the generated native ABI.
It compares the complete encoded bytes and ledger words in its transcript. Pilot
and Wasm check the producer decisions and counts, while the audio codec remains
an external dependency. The player supplies real integration coverage. Sound
itself has zero Rust tests. Synthetic cursor tests cover a nonzero overflow count
and pause. An actual paused session and a 4097-key stream remain untested.

The first Wasm suite failed with `wasm32 Lean certify gate failed (36/337 sites Lean-certified)`.
Unrolling the short recorded play lists kept all comparisons and let Lean check
the trace. Passing sites are bounds or arithmetic obligations, not a proof of
ordering. See evidence.json and oracle/mutations.tsv.

The adapter retains Rust reader, ledger and command objects owned by
session and audio. K requests their operations and specifies command group order.
The bank and output Vec are storage loans. The session token represents one
borrowed reader. The updated Session clock, delivery and type files
are vendored unchanged. Sound takes an existing Unread. Selection and
acknowledgment belong to the caller, so the join omits those operations. Audio command, ledger and type files
are vendored unchanged. The stream uses ga_stream_begin, ga_stream_room
and ga_batch_finish in K. The adapter supplies the placement subset of each
command and attaches history and the returned header before the external
codec runs. The stream loan test covers prefix, placed entity add and
remove, cursor and backing sizes. No core simulation internals are copied.
The current Audio command module checks the 32-word row limit before
allocation. The test tries 134,217,727 and 134,217,728 commands, then
the exact undo-buffer limit and one beyond it. The join also takes the
unchanged Audio and Data constants used by the command module.

The benchmark covers repeated publication of an already encoded effects bank.
The checksum and peak process RSS for each pair are in oracle/bench.csv.
Boundary calls and resizing cost time. These samples say little about complete
take latency or dynamic allocation in audio. Keep shipping Rust.

The first generated scan found a discarded success flag from snd_open.
The cursor test now inspects it. A fresh scan rejected 40 of 40 edits to
encoder and all 8 edits to stream. Changes to the Audio and Session vendor
files are outside these scans.

The updated compiler and pinned Rust toolchain reproduced every answer.
The joined implementation and suite have unique top-level declarations.
There is no arena, signed i64 slice, floating-point arithmetic or dynamic
needle comparison in the producer. Fixed test arrays total at most 832
bytes per function. Replay uses a two MiB Wasm stack. The harness now
rejects duplicate declarations before compilation.

## Baseline and evidence

Six alternating optimized pairs had equal checksums. Median Rust time was
17.788 ms and K time was 13.088 ms. Median process peak RSS was
2176 KiB for Rust and 2176 KiB for K. This shared machine
was under variable load. These measurements do not isolate heap allocation.
See oracle/bench.csv for every observation.

Both Lean builds reported 57 approved and 78 residual sites each.
All 5 groups passed the release, forced-check sanitizer and Pilot
comparison and ran again on Wasm. All 14 targeted mutations were
rejected by Wasm replay. The evidence includes the compiler and Rust version
for this run. Record arguments and floating fields still require joining
sources across both targets.
