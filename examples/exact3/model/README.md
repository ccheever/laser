# exact-model in Laser K

Experimental port of Exact3 fa6a2bcc. K owns the executable model and
version 2 formats. The library exports `model_session`, `model_ledger`,
`model_run` and `model_delivered`. The table maps Rust types, fields, variants and methods
to private K rows, tags and functions. Row offsets are private to the session or batch.
See [coverage.csv](coverage.csv) for the evidence by file.
[EXPORTS.md](EXPORTS.md) lists the stable K imports, layouts and vendor
paths for CapabilityInfo, Ticket and Verdict. A consumer that already
has engine metadata needs only [model_protocol.lsrk](shared/model_protocol.lsrk).
[The second module](shared/model_session_view.lsrk) reads current and
issued values directly from a live model session.

| Rust item | K counterpart | Owner |
|---|---|---|
| lib.rs exports and fixtures module | fixed source join, model_run and model_session | K compilation unit |
| State, Reads::new/get/finish | sorted key/value lists, model_read and model_ledger | K owns the committed map and accumulated reads |
| OwnerId, Ticket | u64 | session allocators |
| OwnerKind, Life, Owner | numeric tags and owner rows with id, parent, kind, key, life | session |
| InstanceKey::new/child/owner_key/create_command | model_instance, model_child, model_owner_key, model_create_command | K path store owns framed UTF-8 segments, caller owns exported value |
| InstanceKey::reload_compatible/reload_compatible_with_slots | model_compatible, model_compatible_slots | borrowed paths and slot declarations |
| Recovery, Kind, Class | kind tags 0..3 (one, stream, recover, unknown), model_durable | intent |
| Capability, CapabilityInfo, both ticket/session/generation/owner/kind/class and Capability::info | model_capability lookup, ModelCapabilityInfo, model_issued_info and model_info_durable | only the session issues authority |
| Source, Write, Ordering, Intent, Proposal | source triples, write and intent rows, two ordered lists | turn until commit, then session history |
| Answer, Completion, Input | command payloads and accepted completion rows | caller input copied at admission |
| App::initial/durable_keys/propose/laws | model_initial, model_keys, model_propose, model_laws | K app selected at construction, reads only via ledger |
| SyncCall and ALL, PressMode, Call | closed mode table (post then Boot, PlanSwap, Resize, Agent, Press), session press flag | command and session |
| Command::from_text/to_text | command rows, model_command, model_command_text | K decoder and writer |
| Verdict and ALL, delivered, fix | declaration-order u32 tags, model_verdict_* functions, model_delivered, model_fix | immutable K tables |
| Status, Work, CapabilityView | work rows with next, status, transport and immutable identity, intent, operation | session and release ledger |
| Outcome, RequestRecord, HeldWork | request rows with tickets, accepted replies, source, turn and outcome, ordered held list | session |
| Observation, Response | model_observe, per-step observations including waited drains, ModelTurn and model_current_turn | K publishes owned bytes to caller |
| DoorSubject::step/observe/records/state_key | model_step, model_observe, model_trace_text, model_state_key | K session owns history and future state |
| Model::new/capability/deliver | model_new, model_capability, model_deliver | K session owns counters, queue and barriers |
| Model::into_durable/from_durable | model_end and model_checkpoint_text, restore-from in model_step | K filters the saved world. The typed adapter exchanges rows on both consumption and restore |
| DurableState::to_text/from_text | model_checkpoint_text, model_checkpoint | K checked durable world |
| fixtures::SOURCE, Fixture::ALL/from_id/setup/model and App | source 1 0 1, scenario tags 0..9, model_fixture, model_setup, model_new and app functions above | K fixture provider |
| Record, Schedule::to_text/from_text | turn rows, model_schedule_text and model_schedule | K replay history and input store |
| trace_text, parse_trace, request_text, parse_requests | model_trace_text, model_parse_trace, model_request_text, model_parse_requests | K version 2 codec |
| serde derives on InstanceKey, Kind, Recovery, CapabilityInfo, Source and Verdict | model_serde field and variant codec | K handles JSON only. The integrated crate omits both serde traits for all six types |

## Read ownership

`model_ledger` takes two disjoint loans of at least 64 words each. The
caller packs the immutable State once at head 25, sets live word 0 to
the used length, and leaves head 46 empty. Only K edits that read set.
Mode 0 reads a key. Modes 1 through 3 propose an action, a completion
value or a completion failure. They return transient proposal rows in
scratch. Even a refused proposal contributes its reads. K counts absent
keys before publishing any edits. On status 1, grow both loans and
retry. Finish copies the ordered read set to the caller's result.
These are trusted private rows, with the same provenance rules as a
live session. See [the ledger](ledger.lsrk) for the complete contract.

## Session ownership

`model_session` takes disjoint loans for live u64 words, transaction
scratch words, UTF-8 input and output bytes. K alone initializes the
session, allocates its linked rows, evaluates a single command, checks
capacity and publishes a new live region. The caller keeps the opaque
live buffer intact between calls. Initialize it to zero before opening.
Never accept a live buffer or a capability from untrusted bytes. The
marker detects misuse of closed storage. It cannot authenticate a forged
graph. Storage may relocate because links are offsets. Discard scratch
on return and release the backing buffers on close or consumption.

The high half of the return is status and the low half is output length.
A refused command still produces an ordinary response. Status 1 leaves
the session and output unchanged. Grow the loans, preserving the live
words, and retry the same operation. Other nonzero statuses reject the
call. Discard the affected session on a trap. The charge is then unknown.

| Mode | Inputs and result |
|---|---|
| 1 | Open with app id, press mode (0 posted or 1 synchronous) and session namespace |
| 2 | One command to waited observations in order followed by the current observation |
| 3 | One deliver command plus the presented session, generation, owner and kind tags. K checks the identity and chooses the local or foreign record |
| 4 | Ticket in the session argument to issued work text, empty if absent |
| 0, 9, 11 | Full trace, canonical search key or current observation |
| 8 | Consume into a durable image. To adopt one, open and step a restore-from command |
| 12, 13 | Check the app laws or close without a checkpoint |
| 14 | Adopt a trusted typed RestoreFrom row in scratch and return step observations |

The last record, including its verdict, is the final entry of mode 0.
The typed test bridge also unpacks that record directly from K's current
row. Supply disjoint namespaces with room for identity allocation. Within
the release oracle's exhaustion cases K wraps session, ticket and operation
increments. Ticket and operation maps enumerate by unsigned key. Release
records and the outbox retain issue order. On successful consumption the
adapter unpacks the saved world from scratch before dropping the loan.
External checkpoint decoding still rejects invalid counters. Mode 14
accepts a typed image produced by the model, including a consumed
image with exhausted counters. Pack a single nine-word command starting
at the used live length in scratch, followed immediately by the seven
image fields and their data. Set scratch word 0 to the total end. K
detaches mutable rows so later requests cannot change the input record.
Use mode 2 for external command bytes. The test adapter reads typed
history from mode 0 scratch. Query keys are for equality within one
build and differ from Rust Debug formatting.

The Rust test adapter retains only the opaque session loan and a test
fault selector. It copies a loan for read-only queries. Rust packs typed
inputs into temporary rows for K's text writers and unpacks published
fields. It never reconstructs a session by running its command history.
K copies the active words into scratch for each call, including history.
Long sessions can still incur quadratic total copying. The adapter retries
short calls by growing the live and scratch loans. The last doubling
saturates at the binding's u32 maximum length. The process still needs
enough memory for the buffers. The ABI takes one slice per argument.
A field larger than one ABI slice cannot be streamed through it.

## Batch interface

Pass writable scratch words (`m`), UTF-8 input (`data`), writable output
bytes (`dst`), operation (`mode`), initial session namespace (`session`)
and selector (`press`) to `model_run`. For schedule execution, choose 0
for posted and 1 for synchronous presses. Fixtures use namespace 100.
The high half of the u64 return is the status, the low half is the
published byte count. Status 0 succeeds. Status 1 leaves the output
unchanged and means to retry from the beginning with larger slices.
Codec errors carry UTF-8 diagnostics. Invalid press selectors return status 48. Discard all scratch on return.
A trap discards the call with unknown charge. Calls retain no pointers.

| Mode | Input and result |
|---|---|
| 0 | Version 2 schedule to trace |
| 1–5 | Parse and re-emit a schedule, trace, request log, durable hex image or command respectively |
| 6 | Verdict ordinal in `press` to repair text. Use `model_delivered` for the corresponding spent flag |
| 7 | Schedule to observations in turn order, waited first, then a line containing `---` and the full trace |
| 8–9 | Schedule to consuming checkpoint or opaque search key |
| 10 | Fixture ordinal in `press` to setup commands |
| 11 | Schedule to last observation, including the empty schedule |
| 12–13 | InstanceKey JSON to owner key decimal or creation command |
| 14 | Two keys and two JSON string arrays, separated by spaces, to slot compatibility as 0 or 1 |
| 15 | Parent key and child parameters as two keys. The latter supplies zero or one appended row segment |
| 16–21 | Read and emit InstanceKey, CapabilityInfo, Source, Kind, Recovery or Verdict JSON respectively |
| 29 | Diagnostic index in `press` to text |

## Binding another K app

The app interface is a set of named K functions linked at build time.
Supply a file in place of the default provider when joining. The engine,
storage and interface files are unchanged. [Echo](oracle/echo.lsrk) is
a complete example with one state and durable key, two ordering keys
and a different source span. The corresponding Rust oracle implements
`App` in [echo.rs](oracle/echo.rs).

```bash
export S="$CARGO_TARGET_DIR/echo"
bash oracle/join.sh oracle/echo.lsrk
"$LASER" build "$S/model.lsrk" --target=wasm32 --release --lean -o "$S/echo.wasm"
```

Implement all six functions below with the parameter names, fixed widths
and `no_gc, fuel` facets shown in Echo. The first two adapt the schedule
surface. The remaining four are the app contract.

| Function | Provider obligation |
|---|---|
| model_fixture(edit m, id) | Validate the id, set MODEL_APP and return 1. Reject unknown ids through model_error |
| model_setup(edit m, app) | Emit the initial sequence of version 2 command lines, possibly empty |
| model_initial(edit m) | Reset MODEL_STATE and initialize the app's ordered slots through model_set. Called at open and restore |
| model_keys(edit m, head) | Append each durable u16 key once using model_append. K uses this list for both checkpoints and state keys |
| model_propose(edit m, r, owner, action, c) | For c equal to zero evaluate an action. Otherwise action is the handler and m[c+5..c+8] holds sequence, answer tag (0 value, 1 failed) and payload. Return a verdict tag |
| model_laws(edit m) | Check the current slots and return zero on success or record a diagnostic with model_error |

A provider uses `model_read` for committed reads, `model_app_write` for
proposed writes and `model_app_effect` for proposed intents. Pass the
turn offset r through to these helpers. Keep signed values in u64 bits.
Supply file, start and end offsets for every source. Effect kind tags
0–3 mean one shot, subscription, durable idempotent and durable unknown.
Ordering 0–2 means independent, read and send, with a u16 key. A durable
intent belongs to owner zero. The engine alone commits proposals and
issues capabilities. A provider is trusted K in the same compilation
unit. K does not type-enforce these private row conventions.

The Rust test adapter binds `Model<Fixture>`. It cannot accept an
arbitrary Rust app callback. The new app path is a K provider. The six
concrete JSON codecs support named records with ignored extra fields,
positional records and both unit-variant forms. Generic Rust serde traits,
other serialization formats and Rust trait dispatch remain outside K.
The integrated crate omits serde entirely, including its derives. The
protocol row is partial. [The two-line public visitor](repro/visitor.lsrk)
gets LSR0105 on this compiler. [The closed control](repro/closed.lsrk)
passes with a named K target. There is no Rust no_std or const-evaluation
claim for the adapter.

## Reproduce

From this directory set `LASER`, `LASER_LEAN_CHECK`, `RUST_TREE`
(the pinned Exact3 root), `CARGO_TARGET_DIR` and `LASER_CACHE_DIR`
to absolute paths. Use a private output directory per run. The check
reads the compiler commit from `K_PIN` or `LASER_PIN`. It records
`rustc --version` and `cargo --version`, hashes both K tools and validates
the 27 reference files against a manifest. Standalone probe builds locate
dependencies through the matching Cargo artifact messages.
The compiler does not report a revision. The pin is a declaration from
the tool provider. Executable hashes identify what actually ran.

The last clean run used K `3214567e49a7c269f30b969994aa3e2fde1541a2`,
`rustc 1.100.1 (20ddd0171 2026-11-25)` and
`cargo 1.100.1 (3acc79c0c 2026-11-05)`.

Use Bash, Python 3, Node, Clang, rustc and Cargo with the lockfile entries
cached. The harness uses locked offline builds. Set SDKROOT if the default
SDK is incompatible. On macOS the scripts also look for the installed
26.5 command line SDK using the package receipt.

```bash
bash check.sh
bash check.sh bench
```

The default command writes [evidence.json](evidence.json) beside the
script. Builds, vectors and disposable workspaces go under the configured
target and cache directories. The separate benchmark uses BSD time with
the -l flag and prints raw paired times and peak process RSS. Set TIME_BIN
to select its executable. The original benchmark predates this audit.

For a library-only build, no Rust checkout or generator is needed.

```bash
export S="$CARGO_TARGET_DIR/k-only"
bash oracle/join.sh
"$LASER" build "$S/model.lsrk" --target=native64 --release --lean --emit-abi "$S/abi"
"$LASER" build "$S/model.lsrk" --target=wasm32 --release --lean -o "$S/model.wasm"
```

The check rebuilds the reference corpus, compares it with the committed
compressed vectors and [audit cases](oracle/audit.json), and checks
the direct-delivery verdicts against the committed text. A separate
Wasm control compares every Unicode scalar with the whitespace set
regenerated by the pinned Rust compiler. The native generated suite compares one million inputs
for each of 15 batch parsing modes and both session text inputs with
the original model and serde_json. Its per-mode totals and seed are in
[evidence.json](evidence.json). No public parameter is floating point.
The adapter check compares the same Rust program on both libraries,
records actual K calls and skips each operation in an isolated copy.
It also bypasses the test fault binding separately. A surviving skip or
a missing required call fails the check.

[The method probe](oracle/adapter/methods.rs) brackets one behavioral
method at a time. The check takes its method list from the integrated
adapter, excludes simple packing and field access, and checks actual
K calls strictly within each bracket. It replays the reference answer
in a separate build per probe and separately skips its specific call.
Two disposable adapter builds restore the original Rust bodies for
Verdict::delivered and Fixture::from_id. The gate requires detection
even though the Rust answers are identical. Another disposable build
pads an open session to 8,388,608 words and requires a real retry.

For a mutation run from this directory, use a disposable
copy with the compiler and cache environment set.

```bash
kmutate serde.lsrk --root . --jobs 2 --max 40 --timeout 120 \
  --fast 'bash oracle/fast.sh serde' \
  --run 'set -e; test -s trial/model.wasm || bash oracle/fast.sh; bash oracle/fast.sh replay'
```

The mutation command joins the sources in each copy, appends the private
tests, builds Wasm with Lean and runs the committed comparisons.
The fast selectors are `serde`, `checkpoint` and `text`. Use `all`
for the general batch subset. The second stage reuses the module in
the same copy. The full gate verifies [sweep inputs](oracle/sweeps.json)
including the compiler pin and recorded test, vector and source hashes.
Historical rows retain the compiler pin used at sampling time.
[The mutation log](mutation-survivors.tsv) maps the original survivors
to their witnesses. [Per-file samples](mutation-sweeps.tsv) distinguish
the retained compiler pin from the new sweeps. The historical sample
is described in [the audit response](AUDIT-RESPONSE.md).

The separate import check stages [the client](shared/tests/client.lsrk)
beside the two modules. It checks record sizes and field offsets in the
generated header, reads actual model sessions through the K imports and
compares the resulting fields with the unmodified Rust model. Wasm runs
the client and checks [every tag](shared/tests/verdicts.tsv) against the
same Rust verdict list. Repeat either shared mutation sample by passing
the corresponding file to this command.

```bash
kmutate shared/model_session_view.lsrk --root . --jobs 2 --max 40 --timeout 90 \
  --fast 'bash oracle/shared-mutation.sh fast' \
  --run 'bash oracle/shared-mutation.sh full'
```

The normal check verifies [the saved inputs](shared/sweeps.json) for these
samples. It does not reseed the sweeps.

## Accounting

The joined library contains 2,521 lines of K and the two importable
modules add 136 lines. The CSV uses the assigned Rust
counts including the empty line after each final newline. Scaffolding
is excluded from port totals. Physical counts include blanks and comments.

| Scaffolding | Source lines | Manifest, data and lock lines |
|---|---:|---:|
| check.sh | 60 | 0 |
| oracle/ excluding adapter | 3,186 | 644 |
| shared/tests/ and shared/sweeps.json | 193 | 47 |
| oracle/adapter/ | 1,533 | 21 |
| repro/ | 10 | 0 |

The shared observation decoder in oracle/subject.rs is counted once.
The adapter includes 1,069 Rust lines, 38 K lines for typed marshalling
and 426 script lines including test fault injection.
The compressed vectors are binary and excluded from physical line counts.
