# Contract analysis in Laser K

Experimental interface at Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
All 11 source rows reached rung 3. See [coverage.csv](coverage.csv) and
[evidence.json](evidence.json) for the measured scope.
Source the lane environment and run `./check.sh` or `./check.sh bench`.

| Rust public surface | K counterpart | Owner |
|---|---|---|
| Related { span, note }, AnalyzeError { id, message, span, related }, Display | ca_related, ca_error, ca_display | K builds ordered diagnostic bytes and references the input span table |
| Analysis {}, check, check_all | ca_check, ca_check_all | K publishes empty success, first or all errors |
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
| contract_types reexports HANDLERS, is_handler, handler_payload, handler_arity, handler_accepts, handler_arity_message | CA_HANDLERS, ca_handler, ca_payload, ca_record, ca_handler_min/max, ca_accept_record, ca_advice | K uses local payload and type projections pending the dependency. Rust forwards public reexports to their original owner |

The caller retains the typed document, external declarations, span identities
and backing loans across each synchronous call. K allocates scratch entries,
decides every analysis result and selects the published prefix. The caller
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

The 567 answers include all 30 diagnostic IDs. Wasm replays the stream.
Optimized native, ASan/UBSan and Pilot also run 18 private tests plus
327 tests of individual K decisions. These substitute boundary values
for the decision inputs, including lookup results. They check the
condition in isolation. The differential vectors check the complete
computation. Each of 32 additional source faults must produce a byte
mismatch. The unmutated dispatch must pass in the same module.

The integration copy contains shells for public types, conversions,
forwarders and the original inline tests. Four additional K variants
expose the faults requested by the original reread test. Cargo runs
both crate tests and 205 contract-lower tests. Cargo ignores three
full-width operand tests as declared upstream. A second integration
link counts entry into the K functions. Both links must reproduce the
entire Rust stream. See research.md for the separate kmutate campaign.

## ABI and storage

`ca_run` takes an operation, a UTF-8 validated preorder document, a
zero-initialized u32 workspace and a disjoint byte output. Each row starts
with a tag followed by six little-endian u32 fields for parent, subtree end,
span identity, line, text length and column. Text follows the header. The
file starts at byte 1. Offset 0 means absent. See tags.lsrk and
oracle/adapter/wire.rs. Callers supply a well-typed tree with the expected
shape. Structural validation alone does not typecheck an arbitrary document.

Use two workspace words per input byte as an initial estimate. Return
0xffffffff requests larger storage and 0xfffffffe rejects the document or
operation. 0xfffffffd refuses unrepresentable sizes. The document limit
is 0x7fffffff bytes because literal references use a sign bit. Workspace
is limited to 0xffffffff words and output to 0xfffffffc bytes. Visit counts
use two little-endian words. For check and check_all a leading 0xff
carries a panic message to the adapter. Otherwise the result counts
output bytes. The internal prefilter
returns a boolean count. Diagnostics carry a NUL-terminated ID, span index
and NUL-terminated message. Empty IDs attach related notes to the preceding
diagnostic. Collections use marker bytes, lengths or terminators as decoded
in oracle/adapter. The format assumes normal Contract identifiers and
NUL-free diagnostic fields. It is a local testing transport.

K owns analysis, traversal, storage within the loans and retry decisions.
The Rust caller owns the original syntax tree, dependency expansion,
checked types, serialization, backing buffers and result reconstruction.
There are 4,731 lines of local K excluding vendors and tests. The oracle
has 1,513 lines of harness and test code. The adapter has 1,313 lines
including shared transport. Counts exclude manifests, lockfile, generated
bindings, harvested vectors, data logs and the copied Rust tests.
See [research.md](research.md) for dependency substitutions and limits.
