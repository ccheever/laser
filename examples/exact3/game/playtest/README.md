# Interactive playtest

Experimental mixed implementation at Exact3
`fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f`. See [coverage.csv](coverage.csv)
for file status and [research.md](research.md) for limitations. The
ordered join in `modules` includes every local definition and the
vendored definitions it uses, selected by `oracle/library.py`. K builds
without Rust source.
The check records `K_PIN` and `rustc --version` in `evidence.json`. The lane uses unchanged files from
base snapshot 007 and the game dependencies at coordinator aa4e82d684.
Remaining Rust dependencies prevent a standalone replacement of
`PlaytestSession<G, A>`. Shipping Rust is unchanged.

## Interface and ownership

Public fields travel with the named value. Numeric discriminants
follow declaration order unless a function documents a wire tag.
The Rust scalar constants and public types are retained for ABI
compatibility. All K operations in the table execute at runtime except
constants and explicitly identified host-only interfaces.

| Rust export or method | K counterpart and owner |
|---|---|
| DEFAULT_MAX_STEP_BUDGET, MAX_STOP_DEPTH, MAX_CHECKPOINTS, MAX_EVENTS_RETAINED, MAX_JSON_LINE_BYTES, MAX_JSON_DEPTH, MAX_GESTURE_ID_BYTES, MAX_RETIRED_GESTURES, MAX_LOOK_OWNERS_REPORTED | PT_ constants with the same suffix, compiled into the consumer |
| ErrorPhase, as_str, PlaytestError, code, default_phase, Display | pt_name returns a span in the K literals. Rust borrows the static string. pt_default_phase and pt_message choose and render each diagnostic |
| FactValue, Cmp, StopOn, validate, StopReason, AdvanceOutcome | pt_check_nodes returns a PtValidation with the failing budget or rendered reason. pt_advance uses pt_stop over ordered predicates and encoded facts |
| ObserveMask, STATE, FACTS, FACTS_DELTA, EVENTS, LOOKS, AUDIO, SCREENSHOT, contains, union, is_destructive | pt_contains, pt_union and pt_destructive at runtime. Rust retains the public const functions |
| LookFilter, LookSummary, LookSnapshot, OwnerActionability | pt_filter and pt_owners, borrowed provider rows and K grouping in first-seen order |
| ResetInputOutcome, FactsDelta, AudioSummary, Observation | pt_schedule, pt_delta and pt_observe. pt_drain supplies PtEvent rows and releases the retained sequence |
| PlaytestAdapter, observe_facts, tick_events, build_id_scene, NoopAdapter | Host callbacks around pt_plan_channels, pt_advance and pt_pick. Host owns the concrete game adapter, default completes with no rows |
| LookProvider, on_reset, on_sync, snapshot, AudioProbe, drain_summary, FrameCapture, capture_png | pt_plan_channels requests optional provider calls. Host owns provider handles and returns borrowed channel data |
| RecordedDrive, RecordedInput, RecordedPin | pt_drive specifies pin and cursor, pt_admit chooses extension or a shared prefix. pt_wire encodes records on export. Rust retains Rc segments and the public Data trait implementations |
| OrderedMap | Host re-export and typed callback maps. K uses ordered byte rows for snapshot and fact lookup |
| PlaytestSession, new, with_look_provider, with_audio_probe, with_frame_capture | Host constructors bind simulation and providers. pt_session controls clock and loss counters. pt_enqueue owns the retained queue |
| set_max_step_budget, set_max_checkpoints, max_step_budget | pt_limit and pt_budget check nonzero limits stored in the host session |
| sim, tick, world_hash, is_paused, settings, set_settings | Host-only simulation and settings access. pt_sync selects reset or sync from the K provider state |
| step, run_until | pt_advance, session requests one core tick and delivery at a time. Post-tick predicates precede the next pause check |
| save_checkpoint, restore_checkpoint, export_checkpoint | pt_save and pt_open own names, ordinals, clock and lease bytes. Core supplies captures and Delivery. Host exports the concrete checkpoint |
| export_drive_bytes | pt_drive refuses while paused. pt_wire writes the envelope, input, event and pin fields and locates borrowed byte spans |
| active_gesture, reset_input | pt_lease and pt_id_detail validate IDs. pt_contacts projects ordered PtContact rows for pt_schedule and observation |
| press, press_leased, release, release_leased, release_all, release_all_leased, tap, tap_leased, axis, axis_leased, message, message_leased, set_args | pt_schedule, pt_submit, pt_input and pt_admit. Host encodes G::Args. Unleased methods omit the id. Publish lease and history after all Sim admissions, restore on refusal |
| pointer, pointer_leased, drag, drag_leased, click_owner, click_owner_leased | pt_pointer, pt_gesture, pt_point_detail, pt_target and pt_owners. pt_pointer_commit writes the admitted contact |
| flick_leased, detent_drag_leased, longpress_leased, longpress_owner_leased | pt_timed, pt_flick, pt_gesture and base_round. K requests authorization, lookup, admission and commit |
| observe | pt_plan_channels, pt_sync, pt_observe and pt_drain. K selects every field of PtChannels |
| handle_json_line | pt_parse, pt_operands, pt_input_request, pt_batch_open, pt_batch_turn, pt_render and pt_envelope. K preflights and sequences nested children. Host binds typed session requests |
| run_stdio_jsonl | pt_line and pt_io. K bounds retained bytes and sequences requests. Host supplies BufRead, Write, flush and I/O errors |
| base64_encode, base64_decode | base_encode64, pt_compact64 and pt_decode64. K removes whitespace and checks quads. Host splits the source into bounded loans |
| ReloadOutcome, as_str, HeldSaveReport, verify_held_save, save_bytes | pt_reload, pt_held, pt_parity, pt_identity_changed and gc_saves_head. Host binds static labels and invokes core save, adoption, isolated simulation and differences |
| CapsuleReplayReport, export_capsule_bytes, replay_capsule_bytes, compare_capsule_bytes | pt_record, pt_capsule, pt_replay, gr_search, gr_search_at, gr_answer, pt_frames and pt_report. K selects and formats details. Host supplies recorded frames, Replay probes, game effects and external Debug or Display values |
| PixelPickReport, pick_pixel | pt_pick, pt_report and vendored idp_validate, idp_rasterize_geometry_id, idp_pick. Host supplies scene data and registered owner metadata |

## Storage and failure

UTF-8 crosses as byte slices. Indices use u32 and byte counts use u64.
Use the paired ABI methods with tables produced by this library or
the typed adapters. Internal tables assume well-formed spans and
correctly sized loans. External JSON and byte payloads use the checked
parsing and decoding entries. Each session has a single publisher.

- A lease change builds into a disjoint buffer. Publish after all
  admissions, restore the in-place simulation on refusal and retain
  the prior lease table. pt_save likewise leaves the old directory
  readable until the host commits its opaque slot.
- The generated PtContact binding carries player, view, pixel coordinates,
  view size and scale. The three float fields cross as u32 bit patterns.
  Rust lends the sort workspace and destination array. K chooses the
  order, reads the stored rows and encodes changes after admission.
- pt_enqueue retains 512 rows. K stores tick and name bytes inline
  through 65,536 bytes. For longer names K stores a non-UTF-8 marker
  and chooses a slot for the original Rust String. K controls eviction,
  compaction and drain. A row is at most 65,548 bytes. Compaction
  keeps the unused prefix smaller than the live data, so the byte
  buffer stays below 65 MiB even when the names together exceed 4 GiB.
  Matching uses one copy of each requested key that occurred this tick.
  The encoded predicates and fact tables still need to fit u32 loans.
  pt_observe borrows the previous fact bytes until the caller has
  materialized the changes.
- The host allocates backing buffers, releases them on drop and owns
  callbacks, opaque handles and IO. K chooses sizes, offsets and
  logical lifetimes for its state. Discard unpublished output on
  a trap. The charge is unknown. Retry ordinary capacity refusals
  only where a function promises the previous state remains valid.

- A single slice has a u32 length. The bindings reject oversized loans.
  Multi-event plans check the element count before asking for space.
  A gesture that would overflow Rust Vec capacity returns status 10
  after validating the required coordinates. The adapter restores
  the panic. A representable Rust allocation above the K slice limit
  instead yields InputRefused. This limits extremely large custom
  step budgets. Ordinary default-budget plans fit. Base64 uses
  multiple windows and checks length before character validity.

## Reproduction

Source the coordinator environment and run `./check.sh`. The reference
defaults to `EXACT3_BASE`. To use a disposable checkout, set `RUST_TREE`.
Absent build and cache directories default to temporary storage. Cargo
reports the library paths in compiler-artifact messages. The check
uses Cargo offline with the game lockfile, Node for Wasm, and the
coordinator's `kmutate` on PATH for the per-file audit. The offline
index must cover the game workspace, including target-specific entries
such as x11rb. Release LTO is disabled for direct rustc linking. On
Darwin, native test links use Clang's SDK default linker. The first
output line names a fresh working directory. All generated files including
`evidence.json` stay there. The committed results are copies from
successful runs. No step updates the checkout.

The check links the original crate for golden values, checks
the committed vectors, verifies both targets, runs three-arm replay,
executes the Wasm tests in Node and verifies recorded mutation inputs
and results. The fresh scratch overlay checks the unmodified
playtest and Drift fixtures with diff. Drift uses playtest through
a dev-dependency. A separate pair of scratch builds records per-case
arguments and results. The traces remain in the printed work directory.
Evidence stores the byte count and hash per case. The check forces an
early error at each K entry reached by the original cases and reruns
a calling case to require its failure. A supplemental wire test runs in
both scratch builds and covers any remaining binding. The committed
[call list](oracle/bindings.tsv) fixes each required entry and its
number of call sites per file. Deleting a call fails that contract.
A separate build replaces the adapter quote function with stock Rust,
requires identical trace bytes and requires the runtime gate to catch
the missing pt_quote call.

For every required binding, [the driver](oracle/consumer.rs) runs
the same public operation against Rust and the mixed implementation.
Each stock result must agree with [the first answer](oracle/effects.json).
The check changes a payload or decision after the real K call. The
mixed operation must then give the exact second answer and exit
normally. A control discards that reply after checking the K call
and supplies the stock result. The comparison must reject it.
[The instrumentation](oracle/outputs.py) has no default change.
It covers 81 bindings and 82 replies, including resolve and group
for pt_owners. A second owner build also runs the two original Rust
bodies after unpacking the K rows. Both replies must fail the same
comparison. A separate quote control calls K then returns the Rust
string. The controls sample results per binding. They do not prove
every field is used at every call site.

The generated differential uses the same Rust game fixture on both
sides. It records counts and refusals
per entry. It reports the seed, iteration and input on the first failure.
The typed comparisons check action points, bounds and flick destinations
by bits, and axis payloads by encoded bytes. The generated inputs cover
both zeros, both infinities, NaNs, subnormals and finite samples for
coordinates, scale, duration, frequency and both velocity components.
The pixel fixture varies all 36 matrix, position and UV components.
The generic replay helpers follow R4 for arithmetic NaNs, comparing
those by class and all other results by bits. The same K library accepts
a target flag for signed-zero ties in Rust min and max. Every replay
tests both x86-64 and AArch64 expectations. The host Rust output must
match the complete committed profile for that target byte for byte.
The public JSONL limit applies at dispatch. The direct parser uses
caller storage sized to its actual input. Its private scratch tape
requires two u64 words per byte and a header word in a single u32
loan. The public JSONL cap is well within that bound.

The check compares each vendored base file with the published snapshots
and requires the newest one. Matching bytes can occur in multiple
snapshots. The latest match is reported. The game copies are pinned by
digest. Changes to sibling files used by the join require identical
production and guard definitions, including transitive dependencies.
For an isolated crate copy, the published digests in
[the manifest](oracle/vendor.tsv) pin those same bytes. See
[the audit response](AUDIT-RESPONSE.md) for individual regressions.

Run `./check.sh k-only` with both `RUST_TREE` and `EXACT3_BASE`
unset to build the native library and Wasm module directly from the
committed K. This writes `standalone.json` in the printed directory.

Native tests require a complete Update 7 JSON entry for the requested
file and a result for each test. A native timeout invalidates the run.
The check retries once and requires complete results on retry.

The main check verifies [the mutation records](oracle/sweeps.json).
It checks the current compiler pin, file hashes, vector and test
sources, probe scripts, vendor manifest, sampled source lines,
[per-file pins](oracle/review-pins.tsv), [results](oracle/review.tsv)
and [named failures](oracle/named.json). It runs two independent
guard tests on native and Wasm for the private argument error slot
and the vendored description marker. It does not rerun frozen sweeps.

When a module or its vectors change, pass only those files to the
audit command, for example `./check.sh audit queue.lsrk`. It writes
`review.tsv` and `named.json` for the selection in scratch. Review
and merge the new rows and update the provenance and digests before
running the main check. The seed is 1, with at most 40 faults and
two jobs per file. The fast probe replays affected fixed cases.
Survivors run the corresponding native suite. Timeouts fail the
sweep. Invalid programs may be refused by the compiler. A named
fault must fail a test in its own family. Each surviving change needs
a test or a [reason for equivalence](mutation-survivors.tsv).

Only parse and queue were swept for this audit. Seven files keep
earlier results on 3214567e and thirteen keep results on 91ed8193.
The source revisions and input hashes distinguish those records
from fresh measurements.

Run `./check.sh bench` for ten alternating pairs of 5,000 base64
encodes of the same 4,096-byte ramp. It writes `bench.csv` and
`memory.csv` in the printed directory. The latter uses wait4 on
fresh processes and normalizes peak RSS to KiB.

## Scaffolding

The 22 local K modules total 2,723 lines. The adapter has 2,086 Rust
lines and 309 Python lines in `oracle/adapter`. The harness outside
that directory has 3,185 Rust, 1,197 Python, 1,500 K and 11 JavaScript
lines. These figures exclude generated bindings, the shell launcher,
vendored libraries, vectors and mutation data. Scaffolding and retained
Rust bodies earn no port credit.
