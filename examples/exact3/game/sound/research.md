# Session traces

[observed] The bank, history and cursor groups match the Rust oracle. The ten takes
use an LCG seeded at 815 to vary tick counts. They include confirmed plays, stale
and replaced entries, a lost delivery count, open at zero with a live stream, close
and reopen. The Rust vector program also runs through the generated native ABI.
It compares the complete encoded bytes and ledger words in its transcript. Pilot
and Wasm check the producer decisions and counts, while the audio codec remains
an external dependency. The player supplies real integration coverage. Sound
itself has zero Rust tests. Synthetic cursor tests cover a nonzero overflow count
and pause, not an actual paused session or a 4097-key stream.

The first Wasm suite failed with `wasm32 Lean certify gate failed (36/337 sites Lean-certified)`.
Unrolling the short recorded play lists kept all comparisons and let Lean check
the trace. Passing sites are bounds or arithmetic obligations, not a proof of
ordering. See evidence.json and oracle/mutations.tsv.

The adapter retains Rust reader, ledger and command objects owned by
session and audio. K requests their operations and specifies command group order.
The bank and output Vec are storage loans. The session token represents one
borrowed reader. Its clock and shared types are vendored, but the delivery
iterator remains a dependency call. Audio command, ledger and type files
are vendored unchanged. The stream uses ga_stream_begin, ga_stream_room
and ga_batch_finish in K. The adapter supplies the placement subset of each
command and attaches history and the returned header before the external
codec runs. The stream loan test covers prefix, placed entity add and
remove, cursor and backing sizes. No core simulation internals are copied.

The benchmark covers repeated publication of an already encoded effects bank.
The checksum and peak process RSS for each pair are in oracle/bench.csv.
Boundary calls and resizing cost time. These samples say little about complete
take latency or dynamic allocation in audio. Keep shipping Rust.

The first generated scan found a discarded success flag from snd_open.
The cursor test now inspects it. A fresh scan rejected 40 of 40 edits to
encoder and all 8 edits to stream. Changes to the Audio and Session vendor
files are outside these scans.

## Baseline and evidence

Six alternating optimized pairs had equal checksums. Median Rust time was
8.044 ms and K time was 7.523 ms. Median process peak RSS was
2176 KiB for Rust and 2176 KiB for K. This shared machine
was under variable load. These measurements do not isolate heap allocation.
See oracle/bench.csv for every observation.

Both Lean builds reported 55 approved and 76 residual sites each.
All 4 groups passed the release, forced-check sanitizer and Pilot
comparison and ran again on Wasm. All 14 targeted mutations were
rejected by Wasm replay. The evidence includes the compiler and Rust version
for this run. Record arguments and floating fields still require joining
sources across both targets.
