# Contract analysis in Laser K

Experimental interface at Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
Eight complete rows and three partial rows have integration evidence. See [coverage.csv](coverage.csv) and
[evidence.json](evidence.json) for the measured scope.
For CLI wrapper analysis, start with [EXPORTS.md](EXPORTS.md).
Set the environment described below and run `./check.sh` or `./check.sh bench`.

| Rust public surface | K counterpart | Owner |
|---|---|---|
| Related { span, note }, AnalyzeError { id, message, span, related }, Display | ca_related, ca_error, ca_display | K builds ordered diagnostic bytes and references the input span table |
| Analysis {}, check, check_all | ca_check, ca_check_all, CaAnalysis, ca_analyze_wrapper, ca_wrapper_messages | K publishes empty success, first or all errors |
| check_surface_arguments, check_routes_root | ca_check_surface_arguments, ca_check_routes_root | K walks authored components and root declarations |
| read_after_assign | ca_read_after_assign | K owns path guards, writes, call stack and provenance |
| send_assigned, warnings | ca_sends (both=true) | K owns per-action branch history and suppression |
| resource_clock_warnings | ca_resource_clock_warnings | K owns the liveness fixed point |
| chord_codes, declares_shortcuts | ca_chord_codes, ca_shortcuts (14) | K owns modifier ranges, key mapping and scan |
| check_shortcut_keys, check_windows_shortcuts | ca_shortcuts (16 and 15) | K resolves literals, orders and deduplicates findings |
| check_properties | ca_check_properties | K owns bound names and visited definitions |
| SuggestionCheck { Keep, Widen, Drop }, check_suggestions | ca_check_suggestions and result tags | K owns slot sets, abstract values and evaluation budget |
| footprint, EffectFootprint { owned_slots, read_shared, write_shared, sources, mutations, nav_verbs, capabilities, touches_focus, touches_layout_visible, arms_timer, reads_clock, uses_shared_queue }, is_isolated | footprint.lsrk, ca_effect, ca_is_isolated | K owns ordered sets and flags |
| ActionFootprint { writes, capabilities, nav_verbs, unresolved, visited }, ProgramFootprints { components, root, actions, clock }, compute_footprints | ca_action, ca_compute_footprints | K owns traversal and witness chains |
| FrameVerdict { Checked, Unknown }, check_only_writes | ca_check_only_writes and verdict tags | K selects first violation and publishes evidence |
| Locality { ComponentLocal, WholeProgram }, check_locality | ca_check_locality and locality tags | K owns isolation and matching |
| expr_read_slots | ca_expr_read_slots | K owns scoped closure |
| contract_types reexports HANDLERS, is_handler, handler_payload, handler_arity, handler_accepts, handler_arity_message | CA_HANDLERS, ca_handler, ca_payload, ca_record, ca_handler_min/max, ca_accept_record, ca_advice | K uses local payload and type projections pending a common checked input. Rust forwards public reexports to their original owner |

The caller retains the typed document, external declarations, span identities
and backing loans across each synchronous call. K allocates scratch entries,
checks the supplied projections and selects the published prefix. The caller
discards all output on insufficient capacity or trap, releases the loans
and retries with fresh storage on capacity refusal. A trap has unknown cost.
No references escape. Rust materializes the ABI return types.

## Running and interpreting the experiment

Run from this directory with LASER, LASER_LEAN_CHECK and LASER_CACHE_DIR
set. The full and benchmark modes also need RUST_TREE pointing to the
pinned Exact3 root, EXACT3_PIN, CARGO_TARGET_DIR, rustc 1.100.1 and cached
Cargo dependencies. The harness uses Python 3, Node, a C compiler, ar
and git. LASER_SOURCE can name the compiler checkout when the executable
is installed outside it.

```sh
./check.sh k
./check.sh
./check.sh bench
```

Each run prints its work directory. The full check writes evidence.json
there and leaves the checkout unchanged. The committed evidence is a
snapshot from a full run. The K-only mode uses oracle/vectors without
reading Rust. The full mode builds a locked offline workspace for the
dependency closure, runs the original tests and requires the stock Rust
harvest to match the committed stream byte for byte. Each vector records
an operation, hex input and hex result.

The 1,796 comparisons cover 24 operations and all 30 diagnostic IDs.
Wasm compares the full stream and probes capacity, malformed rows and
single-byte UTF-8 boundaries. Optimized native, ASan/UBSan and Pilot
replay the vectors and 145 private state, ABI and failure tests.
Fifty-seven injected source changes must change the returned bytes.
A separate three-arm test requires the list and literal-set mutation
to fail in the merge routine. The control must pass in each case.

The independent K import test uses the two files produced by
`python3 -B shared/vendor.py DEST`. Wasm checks result status, raw error
bytes, primary message formatting and refusal behavior across 566
check_all cases. Three use the pinned CLI wrapper builder and the real
style checker. All three also run through the import on native builds.

The integrated copy replaces analyzer bodies with a Rust adapter over K.
It keeps both unmodified inline tests. The original reread test asks
for four deliberately incorrect variants, which also run in K.
The full run checks contract-lower, compares the integrated stream,
compares a million each of generated suggestions, chords and source URLs, and checks
5,000 buttons and 15,000 text nodes. At 10,000, 20,000 and 40,000 slots it
verifies frame and locality verdicts and bounds key comparisons in a
separate traced build. It records K entries and requires an
early return for each operation to break the comparison. Each adapter
entry has a separate control executable. A change to its K result must
change the comparison. Replacing the result with the stock Rust bytes
must defeat that dependency test.
See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for the findings and
[research.md](research.md) for the dependency boundary and mutation run.

## ABI and storage

`ca_run` takes an operation, a UTF-8 validated preorder document, a
zero-initialized u32 workspace and a disjoint byte output. Each row starts
with a tag followed by six little-endian u32 fields for parent, subtree end,
span identity, line, text length and column. Text follows the header. The
file starts at byte 1. Offset 0 means absent. See tags.lsrk, members.lsrk and
oracle/adapter/wire.rs. Callers supply a well-typed tree with the expected
shape. Structural validation alone does not typecheck an arbitrary document.

The footprint adapter emits read rows as a sorted set before component
rows. Each component contains its sorted owned set before shared rows.
Writes follow the source map's unique key order. All three use UTF-8 byte
order. Allowed names can be unsorted and repeated. These are producer
invariants for operations 19 and 20. See [tables.rs](oracle/adapter/tables.rs).

Use two workspace words per input byte as an initial estimate. Return
0xffffffff requests larger storage and 0xfffffffe rejects the document or
operation. 0xfffffffd refuses unrepresentable sizes. The document limit
is 0xffffffff bytes. Numeric negation uses an interior handle. Workspace
is limited to 0xffffffff words and output to 0xfffffffc bytes. Visit counts
use two little-endian words. For check and check_all a leading 0xff
carries a panic message to the adapter. Otherwise the result counts
output bytes. The internal prefilter
returns a boolean count. Diagnostics carry a NUL-terminated ID, span index
and NUL-terminated message. Empty IDs attach related notes to the preceding
diagnostic. Collections use marker bytes, lengths or terminators as decoded
in oracle/adapter. In text fields, the byte 0xfe encodes embedded NUL.
This byte cannot occur in validated UTF-8. The adapter reverses the
mapping before returning a diagnostic. A 0xfd field denotes an empty
chain member or present empty slot. A bare zero ends a chain or
denotes absence. Display returns raw UTF-8 with an explicit byte count.
Span IDs follow first occurrence. cp_intern indexes four-coordinate keys in a growing K table.

K owns analysis, traversal, storage within the loans and retry decisions.
The Rust caller owns the original syntax tree, dependency expansion,
checked types, serialization, backing buffers and result reconstruction.
The integrated adapter passes raw Ty and TypeExpr rows, numeric bits
and shallow syntax handles to K. cp_project formats the fields and
cp_scope emits children with their lexical bindings. K checks all
matching module declarations for send membership. The caller supplies
the Expanded argument of check_suggestions. The adapter calls Rust
expand_file for retained action checks.

General inference under pattern scopes and full retained expansion
remain open. A single document still has u32 offsets. This prevents
promotion of suggestions.rs even though K owns its decisions.
Run `python3 -B repro/check.py` for the three dependency and width
probes. They reproduce limitations and earn no coverage credit.

The implementation has 5,161 lines across 40 local K modules including
the public wrapper, plus the generated Unicode table. The oracle has
4,972 lines of Rust, Python, JS and K in its top directory and 1,696
lines in the adapter directory. These counts exclude manifests,
lockfiles, vectors, logs, generated bindings and copied reference modules.
