# Session API

Interface plan for the pinned Rust crate. Coverage records delivered behavior.
The sa_ prefix identifies this crate. Wire records are schema-indexed views into
borrowed UTF-8. The caller owns a complete frame until all views expire.
K checks the frame and publishes a length only on success. A stream owns
unconsumed bytes. A formatter caller owns the destination and discards a
failed prefix. No mutable state is shared between connections.

| Rust public item (including all variants) | K interface | Owner |
|---|---|---|
| Request, Op, Until, Reply, DeliveryReport, Answer | sa_encode request and reply schemas | K owns wire fields, tags and option policy |
| LONGEST_WAIT_MS | SA_LONGEST_WAIT_MS | K constant |
| Ended, Called, EditRefused, EditedStyle, EditPlace | sa_encode nested schemas | K |
| Refused, Code, Refused::new | sa_refused, sa_encode | K checks code and message |
| checkpoint, parse_checkpoint | sa_checkpoint, sa_parse | K formats and validates both numbers |
| send, receive | sa_plan, sa_send, sa_receive, sa_fill, sa_write | K frames, host executes stream calls |
| Published, Unrouted, selection, Mount | borrowed foreign payloads | engine and host API |
| OpenVerdict, WorkHandle | sa_visit, sa_encode | K visits fields, orders keys and checks diagnostics. Serde supplies foreign payloads |
| Range, Recorded, Input, Handler, Written, Issued, Commit, Revisions | sa_encode, sa_format | K formats turns and selects omissions |
| Cited, Cited::of | sa_cite, sa_format | K selects fields, caller retains copy |
| Settled, How, Requested, Stated, Noded, Absent, Excluded, ProvenanceExpired, Why | sa_encode, sa_format | K selects explanation and line order |

Run ./check.sh with RUST_TREE pointing at the pin and the compiler and cache
environment set. ./check.sh bench compares checkpoint formatting on the same
deterministic u64 pairs, including allocation of each returned string.

## Shared K consumers

[EXPORTS.md](EXPORTS.md) lists the stable layouts, input contracts and
files for the session and CLI. The optional K join adds per-slot storage
and the paged archive reader to the existing wire and display functions.
The resident store copies values before publishing offsets. No input
buffer has to survive publication there.

| Rust items | Shared K interface | Lifetime |
|---|---|---|
| Requested, ProvenanceExpired | SaRequested, SaExpired, sa_project_page | Per-slot immutable archive backing until exclusive replacement or retirement |
| WorkHandle, OpenVerdict | sa_store, sa_lend, sa_work_handle, sa_open_verdict | Dedicated versioned K arena |
| Request, Op, Reply, Answer, Refused, Code | sa_receive_one, sa_send_one, sa_request, sa_variant, sa_reply, sa_read_refused, sa_code, sa_render_diagnostic | Same arena, diagnostic scratch for one call |
| Until | sa_suspend, sa_resume, sa_finish_wait | Dedicated resident slot with decoded plan, paths and schema |
| Why::Build, host BuildRecord | web_build_record_why, sa_build_why, sa_build_record, sa_build_outcome | Caller owns the receipt and result loans |

Use `./check.sh shared` for Lean, native, sanitizer, Pilot and Wasm
checks without the Rust workspace. Both the full and build-only commands
include this gate. The source join is in oracle/shared.py. The main
adapter still links only the original API order. These tests cover
the published K interfaces independently of downstream adoption.

## Build and evidence

Use the compiler and Lean checker from LASER and LASER_LEAN_CHECK. Set
CARGO_TARGET_DIR and LASER_CACHE_DIR to private scratch paths. Supply K_PIN or
LASER_PIN and EXACT3_PIN or RUST_PIN. The runner joins the files in order, builds
the release library without reading the Rust tree, then copies the reference
workspace into the target directory. Its two Cargo installations use the
same test files. The dependent is exact-session-host-engine, which imports
the API through the exact-session re-export. This directly exercises
framing, checkpoint traffic and the nested request and reply schemas.
After both suites the runner links the oracle to the adapter and compares
all 279 answers again. The handle cases cross send and receive. The text
comparisons call Display and Cited::of on the installed implementation.

sa_plan takes a Rust type name and selects the schema, direction flag,
initial output capacity and sizes for subsequent loans. Rust resizes the
buffers to those sizes. For a record kind, sa_encode consumes one JSON value and emits fields in
declaration order. The numeric row IDs and optional markers are documented
in schema.lsrk. The schema stack is bounded to 128 frames.
Bit 31 marks serialized output. Deep serialized values use a container
stack in the caller's output loan and retain their supplied byte order. A negative length
signals insufficient capacity (-1), invalid input (-2), or a request for
more scratch space (-3). Three empty scratch loans select K arrays
with 256 slots each for the key index, diagnostic pool and text. A
larger retry uses caller storage. The caller
must discard the destination on failure. sa_format selects the display
mode and normalizes into a private byte arena before calling sa_render.
It returns -4 for an unrepresentable temporary allocation.
The internal sa_render operation expects the serialized
form of a typed value, with kinds 0 to 6 for Input, Handler, Written,
Commit, Recorded, Cited and Why. It has the same unpublished-buffer rule.
An empty row loan selects a K byte arena for Recorded and Why. Its
capacity is three times the input length plus 64, saturated at the
maximum u32 length. Allocation or size
failure returns -3. Other display kinds use no row storage.
sa_fill drives incremental reads using the upstream host protocol.
sa_write supplies the next byte offset, flush request or terminal status.

Rust still constructs and visits the foreign typed values using serde and
serde_json, including 16 remaining Serde derives. Its writer supplies the serialized
representation to K. Its reader converts the K result to T. K skips unknown
fields of root record objects with a growable stack. Rust still handles
foreign visitors, nested unknowns outside that path and error details. K
checks canonical schema traversal, field ordering, omission rules,
UTF-8, numeric bounds, framing and display. Open generic payloads and foreign
subtrees without local type codes retain the supplied representation.
All three API source files remain partial. See research.md for gaps.

## Record ownership

WorkHandle and OpenVerdict are canonical UTF-8 records with numeric
type tags 40 and 41. K checks the typed fields and constructs the output
in a caller-provided byte region. A type 06 result uses the base key index
and sa_value_bytes. K validates and copies numeric tokens verbatim
while sorting live keys and re-escaping strings. A finding uses the diagnostic node pool and its typed codec.
A short output or temporary loan invalidates the entire unpublished
record. The installer generates the two consumer struct layouts from
the K field table. The original handles.rs is absent from that build.
sa_visit and sa_struct control the field order and map and sequence
access for 17 public structs, even during direct consumer Serde calls.
Each SaFields cursor keeps the set of fields already read. K handles
duplicate keys, required fields and ordinal lookup. The generated bridge
passes typed fields to the foreign trait and converts its errors.

Recorded and Cited use the same schema visitor. The upstream Studio
field table supplies operation and argument names. The engine arrival
codec handles both permitted clock forms. The host build and mount
formatters read typed rows that K constructs in temporary storage.
Display consumes canonical input. A foreign formatter receives the
finished UTF-8 text. K retains no references to either buffer.

## Running the oracle

Use Rust 1.100.1. The runner compares fresh answers byte for byte
with oracle/vectors.lsrk and appends the private K refusal checks.
## Mutation checks

The full check verifies the recorded sweeps against the compiler pin,
ordered K sources, every vendor file, tests, vectors and runner inputs.
The baseline suite runs afresh on all three arms and Wasm. Each directed
fault must fail a test. A focused driver stops at the first false
result in a test that can reach the edited file. An inconclusive run
requires a complete three-arm report with a failing test. The recorded
test names, stages and changes are in oracle/directed.json.

Run `SESSION_MUTATION_JOBS=2 python3 -B oracle/sweeps.py` to recreate
the directed report under CARGO_TARGET_DIR. To sample an edited file
from this directory, use the following command and save its TSV in
scratch. The fast command reads only the committed oracle and K.

```sh
kmutate wire.lsrk --root . --seed 971 --max 6 --jobs 2 --timeout 3600 \
  --fast 'python3 -B oracle/replay.py --fast wire.lsrk' \
  --run 'python3 -B oracle/replay.py' --out "$CARGO_TARGET_DIR/wire.tsv"
```

After reviewing any survivors, install the directed JSON as
oracle/directed.json and pass the sample TSV files to
`python3 -B oracle/review.py` to write the sample table and manifest.
Use a fresh compiler and source comparison when the inputs change.

The oracle includes 1,799 Rust lines for probes, benchmarks, generation
and comparison, 811 Python lines for preparation, verification and
replay, 11 Wasm driver lines and 443 private K test lines.
The adapter and its installer add 395 lines.

## Clean checkout

Use the environment above and Rust 1.100.1. Run ./check.sh build with
RUST_TREE unset to verify and build K alone. For the full ./check.sh and
./check.sh bench set RUST_TREE to the pinned export. All build outputs
go under $CARGO_TARGET_DIR/exact-session-api, including build.json,
evidence.json and bench.csv. The committed files are snapshots copied
after successful runs. The runner never updates files in the checkout.

The full check also builds oracle/generated.rs with the unmodified API
package and links the release K archive. It runs one million seeded
iterations, including a positional diagnostic and an Ended field
comparison on every iteration. For integration, oracle/observe.py instruments a scratch copy
of the generated Rust bindings. It records a hit only after a successful
native call, checks oracle/required.txt and repeats an exercising command
with each binding separately returning early. The test or its output
comparison must fail. The runner refuses a compile failure in place of
a skipped call. The extra probe runs against both installations and
compares their output byte for byte. See research.md for its scope.

The 25 isolated probes cover six reads, four writes, direct field
visits, routing, framing, omission, display, citation, checkpoints and
refusal construction. Each must enter its own bindings and match the
original Rust answer. The harness checks 61 early returns and changes
20 successful results in addition to the reader and writer byte checks.
A rejected checkpoint
and a skipped parser both yield None, so the invalid-input check
changes the successful binding to return a specific pair. Other
challenges independently change the formatted bytes, returned length,
two parsed numbers, acceptance flag, refusal code and message. The send probes compare bytes at
the native returns and the actual writer, including successful calls
whose output has been changed in the scratch binding. The additional
delivery_errors run compares one million refusal messages and cursors.
The receive probes require a changed native digit to reach the returned
record. They also corrupt the output to verify that the observer
detects a successful Serde recovery from an original frame. Any such
recovery in the ordinary installed comparison fails the check.
number_sweep compares one million finite f64 sends and one million
decimal receives against Serde on both installations. It also checks
signed zeros, both infinities, a NaN, a subnormal and the minimum normal.
Nonfinite JSON output is null. Decoded numbers are compared by bits.

The build checks base against the newest published snapshot, currently
007. It checks every other vendored file against its source in this
checkout, including those outside the join. The inventory in
oracle/peers.txt detects additions and removals. See AUDIT-RESPONSE.md
for the audit regressions and mutation samples.
