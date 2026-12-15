# Session wire study

The first five cases use Cursor on the pinned receive implementation. They compare
the unconsumed oversize slice and the exact boundary using a count and the last
two lines. The direct Rust test still needs the entire buffer at the ABI.
The host K snapshot has no read_reply. sa_chunk and sa_next stand in for it.
The compiler cannot accept a generic serde parameter. See the lane blockers.

## Wire and display

The runner uses snapshot 002 of base for UTF-8, decimal conversion, JSON
syntax, escaping and number display. The source join strips import lines
from the temporary build unit. Vendored files remain byte-identical.
The joined unit uses private record helpers and mutable views, beyond the
plain integer record import surface of the current compiler. The earlier
directory and layout graph examples informed the explicit publication rules.
No code from them was necessary.

The local sa_field, sa_value and sa_end helpers locate typed fields because
base_json would sort the keys as a generic Value. sa_wire instead walks the
schema and reconstructs record order with a fixed stack. sa_mount and
sa_build implement host text forms missing from the host snapshot.
Studio operations and diagnostic payloads remain foreign. Snapshots of
the published engine, host, studio and style K files are under vendor.

The test suite includes 161 comparisons and two private refusal checks.
The 26 seeded edits each produce at least one failing test across the
three-arm run. Lean approved 889 sites and kept 362 checks. Wasm ran 163
tests. The 16 MiB cases in Pilot use a prefix count and actual suffix.
The unmodified Rust integration test uses complete buffers. The 14 tests
of the consumer passed through the adapter. Running the oracle a second time
with that adapter reproduced all 161 answers including the handle and
explanation cases. See evidence.json for commands
and the mutation list. Generated vectors are in the scratch target under
exact-session-api/vectors.lsrk.

A canonical Rust serialization is the input to display. In particular
the formatter passes through quoted Type text and the Studio payload.
This does not prove equivalence on arbitrary JSON spellings. There are
no exhaustive comparisons of all foreign schemas, serde error messages,
alternate positional struct encodings or allocation failures. K accepts
a fixed-width wire subset. The generic trait bridge and externally owned
payloads prevent claiming an independent Rust-free replacement for every
consumer. Joining the schema with base also increases verification cost.

## Timing and memory

The declared workload allocates a returned string for each of 100,000
checkpoint pairs. The Rust comparator is the pinned function compiled at
opt-level 3. The K arm includes the generated slice call, a 37-byte
vector and UTF-8 conversion. Each of nine pairs checks the sum of all
output bytes and alternates execution order. Median elapsed time was
13.328 ms for Rust and 8.830 ms for K. The median paired change was
−34.4%, with individual changes from −51.0% to +128.3%. The slowest K
sample took 55.277 ms. A separate single-arm process per side used 768
and 1,536 KiB peak RSS respectively. These process high-water marks
include runtime and executable pages. See oracle/bench.csv for raw samples.
An earlier shared-machine run had substantially lower absolute times.
Neither this noisy microbenchmark nor the correctness runs establish
production parity. Full transport timings and heap profiles are missing.

## Wider consumer

The engine imports this API via exact-session. In addition to its 14
passing tests, the engine pair run passes all 51 tests across the API,
engine and conformance packages with both K libraries installed.
The direct exact-session library suite has eight failures on the Rust
pin. With both adapters it again produced 265 passes, the same eight
failures and 17 ignored tests. Five need playwright-core, two fail on
ambiguous selection and one expects three notes tests where four ran.
This suite remains a failed check. The lane blockers file has both outputs.
