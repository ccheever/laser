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

The adapter retains Rust reader, stream, ledger and command objects owned by
session and audio. K requests their operations and specifies command group order.
The bank and output Vec are storage loans. No session port is available. The
session token represents one borrowed reader. Audio command and ledger sources
are vendored unchanged for the dependency, with Rust providing their public
API in the overlay. No core simulation internals are copied.

The benchmark covers repeated publication of an already encoded effects bank.
The checksum and peak process RSS for each pair are in oracle/bench.csv.
Boundary calls and resizing cost time. These samples say little about complete
take latency or dynamic allocation in audio. Keep shipping Rust.
