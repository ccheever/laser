# Carrier findings

## What ran

The [replay](evidence.json) uses 43 Rust-generated cases and 13 K tests
of private state and malformed inputs. It compares exact ask and answer
bytes, failure categories, plan listings and decoder errors, source
selection and framed SHA. The K tests cover private queue transitions,
recorder slot reuse, stop and retry, manifest projection, path order,
symlink cycles, process termination and Cargo output selection. All 56
ran on native O3, ASan/UBSan, Pilot and Wasm. The suite rejected 33
source mutations. Both targets passed the Lean gate with 1,925 approved
and 872 residual sites each. Residual sites remain unproved.

Integration links generated bindings in a private copy. The original
build.rs tests and build_tests.rs stay intact. The regular run includes
13 unit tests, one built test, five process tests and ten Caltrain tests.
One of the 13 exercises only the platform input implementation. The two
ignored builds run explicitly in a second pass. They build a Caltrain
worker, exercise real calls and check cache reuse. The drawing
configuration runs three more tests including current color and
direction and a panicking executor. Child death, broken framing, same
and different digest races and a full pipe are exercised by live tests.
The static vectors cover a subset of the live cases. They cannot
establish timing equivalence, arbitrary thread interleavings or cleanup
under every OS fault. No Windows host was exercised.

## Ownership and dependencies

K validates the value tape before requesting a data call and formats
listings including decode failures. It owns call wire encoding, parsing
and failure selection. The adapter projects the opaque app's query into
a completion, catches unwinds, materializes typed values and dispatches
I/O. The serde facade still handles foreign Reply variants and malformed
input diagnostics. Byte-equivalence for all serde spellings, escaped
member names and duplicate fields remains unproved.

Path interning keeps a FIFO for graph discovery and a distinct sorted
order for hashing. K chooses cycle and hidden-entry handling, SHA frames,
config error policy, cache rechecks, staging and publication. The host
retains the filesystem recursion stack, some digest framing order,
environment collection, system path joins, Cargo launch and I/O error
strings. The TOML projection handles the fixture grammar including
literal, escaped, dotted and target-specific paths. It preserves other
attributes in crates.io patches. Formatting can differ from toml's
reserialization. General multiline TOML, registry edge cases, invalid
manifest diagnostics and sorting of non-UTF-8 paths need further work.

The worker asks K to reserve credit before sending and to decide
between settling a full draw and retaining a retirement for retry.
K owns the surface and recorder indexes, chooses which opaque handle
to swap out, and uses the logic ABI lane's draw encoder and reply
decoder. Session::draw and its live drawing contexts remain in the app.
Rust holds typed generic capabilities, channel buffers, synchronization
objects and callbacks. Platform-specific input.rs is left untouched.

Base snapshot 002 supplies the text, number, JSON, SHA and hex helpers.
The exact num, style API tape, kernel style words and logic ABI files
are vendored unchanged. The numeric files are from 4c2a6677. The
later records file adds only the unused NumSegment record. The local
merge at a4758abd supplied the ABI codec.
The plan/values bridge, session owner and formatting code need a native
Arena. value.lsrk is the local portable reader and renderer. The data
seam port has no untyped plan value renderer yet. manifest.lsrk is a
local Cargo subset. A shared full TOML reader would replace it. Native
integer record imports cannot move callback payloads or borrowed views
and do not remove the joined build for both targets.

## Failures and baseline

The first link failed with "ld64.lld: error: undefined symbol: printf".
The driver removes the forced linker only for Laser commands. A graph
integration run with a target directory shared across two workspaces
failed with "error[E0463]: can't find crate for exact_core_engine" and
"error: doctest failed, to rerun pass -p caltrain --doc". Isolating the
carrier Cargo output fixed the rerun, including doctests. A binding
named out failed Beam lowering. Explicit edit arguments and a local
named expected resolved the graph test compilation issues.

The [nine alternating pairs](oracle/timing.txt) cover 50,000 empty-list
echoes. The Rust median was 2.25 ms and the linked K adapter median
was 3.18 ms. Checksums matched. Combined process peak RSS was 2,211,840
bytes from macOS time -l. This includes the app and the native bridge.
It cannot isolate per-arm memory, process startup or drawing throughput.
