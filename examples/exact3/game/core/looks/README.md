# Looks, publications and restart history

The table fixes the intended interface. See [coverage](coverage.csv) for
implemented subsets and evidence. The simulation owns one store per world
or overlay. Frames lends staging and release buffers, commits the prepared
roots together and retries unfinished cleanup. An owner key borrows a range
in the session's immutable canonical key bytes. Changes borrow a row only
while that store is read. An insertion epoch guards slot reuse even across
an aborted frame. The observer retains two presents and three summaries.
The optional projection owns the name table, values, immutable payloads and
two-present log. Tracks and declarations are caller values.

| Rust | K | State owner |
|---|---|---|
|enum `Owner` &nbsp; Entity (0), Instance (scope, key)|`GcOwner`|Caller value|
|function `Owner::ordered_ordinal`|`gc_owner_ordered_ordinal` and `gc_looks_paged_ordinal`|Caller value|
|enum `Change` &nbsp; Added, Changed, Removed|`GcChange`|Looks session|
|struct `LookChange`|`GcLookChange`|Looks session|
|function `LookChange::owner`|`gc_look_change_owner`|Looks session|
|function `LookChange::look`|`gc_look_change_look`|Looks session|
|function `LookChange::change`|`gc_look_change_change`|Looks session|
|function `LookChange::value`|`gc_look_change_value`|Looks session|
|struct `Looks`|`GcLooks`|Looks session|
|function `Looks::serial`|`gc_looks_serial`|Looks session|
|function `Looks::reset_serial`|`gc_looks_reset_serial`|Looks session|
|function `Looks::starts_over`|`gc_looks_cursor` and `gc_looks_starts_over`|Looks session|
|function `Looks::restart`|`gc_looks_restart`|Looks session|
|function `Looks::changes`|`gc_looks_changes` and `gc_looks_log_probe`|Looks session|
|function `Looks::row`|`gc_looks_row`|Looks session|
|function `Looks::get`|`gc_looks_get`|Looks session|
|function `Looks::before`|`gc_looks_before`|Looks session|
|function `Looks::instances`|`gc_looks_instances`|Looks session|
|function `Looks::len`|`gc_looks_len`|Looks session|
|function `Looks::is_empty`|`gc_looks_is_empty`|Looks session|
|function `Looks::breaks`|`gc_looks_breaks`|Looks session|
|function `Looks::searches`|`gc_looks_searches`|Looks session|
|enum `Curve` &nbsp; Linear, EaseIn, EaseOut, EaseInOut, Step|`GcCurve`|Caller value|
|function `Curve::ease`|`gc_curve_ease`|Caller value|
|struct `Phase`|`GcPhase`|Caller value|
|assoc const `Phase::ZERO`|`GC_PHASE_ZERO`|Caller value|
|function `Phase::from_bits`|`gc_phase_from_bits`|Caller value|
|function `Phase::bits`|`gc_phase_bits`|Caller value|
|function `Phase::as_f32`|`gc_phase_as_f32`|Caller value|
|trait `TrackValue`|`GcTrackSpec` for built-ins and arrays|Caller value|
|function `TrackValue::is_finite`|`gc_looks_finite` and `gc_track_finite`|Caller value|
|enum `TrackFault` &nbsp; FloatBoundary, ZeroDurationValue, NonFiniteTarget|`GcTrackFault`|Caller value|
|struct `Track` (value, target, start, phase, ticks, curve)|`GcTrack`|Caller value|
|function `Track::constant`|`gc_track_constant`|Caller value|
|function `Track::ends`|`gc_track_ends`|Caller value|
|function `Track::deadline`|`gc_track_deadline`|Caller value|
|function `Track::at`|`gc_looks_typed_sample` and `gc_track_at`|Caller value|
|function `Track::at_fraction`|`gc_looks_typed_sample` and `gc_track_at_fraction`|Caller value|
|function `Track::at_seeded`|`gc_track_at_seeded`|Caller value|
|function `Track::retarget`|`gc_looks_splice` and `gc_track_retarget`|Caller value|
|function `Track::retarget_seeded`|`gc_track_retarget_seeded`|Caller value|
|module `publish`|`gc_publish_*`|Projection|
|struct `Publication / publish::Publication`|`GcPublication`|Caller value|
|function `Publication::named`|`gc_publication_named`|Caller value|
|function `Publication::shape`|`gc_looks_sidecar` and `gc_publication_shape`|Publication directory|
|struct `Publish / publish::Publish`|`GcPublish`|Caller value|
|function `Publish::new`|`gc_publish_new`|Caller value|
|function `Publish::name`|`gc_publish_name`|Caller value|
|function `Publish::born`|`gc_publish_born`|Caller value|
|function `Publish::bytes`|`gc_publish_bytes`|Caller value|
|function `Publish::refusal`|`gc_publish_refusal`|Caller value|
|struct `publish::PublicationRefusal` (0, 1, 2, 3)|`GcPublishPublicationRefusal`|Caller value|
|function `publish::list`|pending game registration|Rust list macro|
|function `Looks::publications`|`gc_looks_publications`|Projection|
|function `Looks::publication_changes`|`gc_looks_publication_changes` and `gc_looks_log_probe`|Projection|
|function `Looks::has_publication`|`gc_looks_has_publication`|Projection|
|function `Looks::read_publication`|`gc_looks_reader` and `gc_looks_read_publication`|Projection|
|function `Looks::publication`|`gc_looks_publication`|Projection|
|struct `publish::PublicationChange`|`GcPublishPublicationChange`|Projection|
|function `publish::PublicationChange::name`|`gc_publish_publication_change_name`|Projection|
|function `publish::PublicationChange::value`|`gc_publish_publication_change_value`|Projection|
|function `publish::PublicationChange::bytes`|`gc_publish_publication_change_bytes`|Projection|
|function `publish::PublicationChange::withdrawn`|`gc_publish_publication_change_withdrawn`|Projection|
|function `publish::PublicationChange::stated`|`gc_publish_publication_change_stated`|Projection|
|struct `publish::Names`|`GcPublishNames`|Projection|
|function `publish::Names::get`|`gc_publish_names_get`|Name index|
|function `publish::Names::insert`|`gc_publish_names_insert`|Name index|
|function `publish::Names::remove`|`gc_publish_names_remove`|Name index|
|function `publish::Names::reserve`|`gc_publish_names_reserve`|Name index|
|function `publish::Names::work`|`gc_publish_names_work`|Name index|
|function `publish::Names::seed_linear_search`|`gc_publish_names_seed_linear_search`|Name index|
|function `publish::Names::seed_withdrawal_rebuild`|`gc_publish_names_seed_withdrawal_rebuild`|Name index|
|function `Looks::publication_name_work`|`gc_looks_publication_name_work`|Name index|
|function `Looks::seed_publication_name_work`|`gc_looks_seed_publication_name_work`|Name index|
|enum `Restart` &nbsp; Restore (0), AnotherHistory|`GcRestart`|Lazy observer|

Run `./check.sh` with RUST_TREE pointing at Exact3, the two Laser tools
and both cache directories set as in PORTING.md. Use `./check.sh build`
for just the two production targets without Rust. The Rust harness is
scaffolding and is excluded from coverage.

## Current implementation

K owns the three-slot restart summary, both name directories, the
preorder declaration walk and its refusal location, scalar and packed
colour sampling, and endpoint selection for generic tracks. K returns
action 3 for debug fixed-point overflow. The local scalar results
carry the overflow flag alongside the value. Read the value only on
success. See [NOTES](NOTES.md) for session loans and transfer rules.

The native table uses `gc_looks_directory_step` and
`gc_looks_directory_reserve`. K chooses the probe, compares windows of
borrowed strings, computes insertion and removal positions and charges
work. The adapter lends descriptors and performs K's requested storage
operations. `gc_looks_directory_project` selects the projection edit,
birth and swap repair. The self-contained packed alternative in the
table above uses u32-sized loans and moves trailing bytes on edits.
Its projection stores shape IDs and byte spans. A returned read is a
validated span for a caller with a matching shape. Debug formatting
covers accepted records with unescaped printable names.

The native Looks row log lends one serial per probe. K selects each
probe and the first retained entry, both for reads and for expiry.
The probe sequence follows Rust partition_point exactly. Expiry can panic
on MAX + 1, so a speculative read beyond the cut can change the answer.
The publication owner reads its own cells, uses a binary search for
reader cuts and drops expired entries at gc_projection_begin.
`gc_looks_cursor` handles the clear and checked reader arithmetic
before the ordinary window decision. `gc_looks_advance` checks both
the presentation serial and the preparation epoch. These checks apply
in every game profile. The adapter maps failure to the original panic.

The live bridge uses the generated GcLooksLife and GcLooksStamp layouts
for row birth, last change, scope and epoch. GcLooksArrival selects the
matching neighbour for dense arrivals. K requests the clone, empty
buffer or swap appropriate for each preparation and commit. The host
executes that request against the erased Rust value. The separate
import test in oracle/graph.lsrk uses the same records across modules.

[The scalar specialization](scalar.lsrk) owns the instance key, slot,
current and previous values and publication history for a game with
one u32 instance and the same u32 published under one name. It uses
the Core shared providers for interning, comparison, cloning, typed
reads, prepared map publication, work counters and retirement. The log reads through a separate claim after
replacement or removal. The K run compares six observations at each
of 16 presentations with [the Rust game](oracle/scalar.rs). See
[the calling convention](NOTES.md) for capacity and lifetime.
This closed path is separate from the generic Cargo adapter.

[Segmented instance keys](segmented.lsrk) use the shared pieces provider.
A native comparison borrows each Rc and captures a complete key. K issues
one serial, seals the pages, compares the scope and bytes and releases
the claim. The first 64 bytes use stack storage. Longer keys use additional
4,096-byte pages. The ordinal reader accepts a split prefix or suffix.
The public Rust Owner still holds the original Rc across frames.

The live [track operations](dispatch.lsrk) use the registered K
interpolation routines for primitive, vector, quaternion, pose and array
fields. The descriptor carries the element count from the declared array
dimensions. The shared TrackValue provider checks finiteness, samples
into detached storage and splices a validated target. A Track passes
its eased weight once. The derive lends the Timed
track fields for the K deadline calculation. Empty boxes and Still have
no deadline. The game's own callbacks remain available for other types.

[The publication codec](codec.lsrk) uses the shared graph, reader and
writer for all eleven numeric and boolean primitives and fixed arrays
of those primitives. The Rust bridge supplies typed bit conversions
and detached output storage. The driver compares one million generated
inputs, including truncated values, trailing bytes, invalid booleans,
NaN payloads and signed zeros. An independent million comparisons use
the original Lerp and Track deadline implementations.

The live projection uses Core's shared GcProjection and GcProjectionCell.
The K owner prepares a detached root, filters by look ID, records sets
and withdrawals, and requests typed values after row commit. It chooses
births, repairs the dense directory and retains the two-present log.
The adapter registers static strings and lends immutable payloads by
slot. K reassigns those slots before publication, keeping superseded
values readable through their last log entry. The clone bridge transfers
the committed header and cells through a nine-word loan. The standalone
batch ABI also exercises the slot and retained-name protocol.

[Publication declarations](catalog.lsrk) use a shared directory and
declared Data graph. K binds each static name, shape and decoder slot
and seals the candidate. A value keeps its declaration through the
last log read. The live reader looks up the name and current value
before asking for the requested shape. It can bind a new request in
a private copy. K returns absence, mismatch or the decoder operation.
Rust supplies the original Shape metadata and the custom decoder body.

GcLooksField carries field and type name spans, tag and
type ID beside the three-word limit nodes. K compares those rows and
the names, ignores capacities for equality, constructs the refusal
path and assembles the two reader errors. Rust supplies the live Data
declaration, the Debug and Display fragments, Rc payloads and static
string handles. The names, shape nodes, payload and diagnostic output
for a single declaration still need to fit individual u32 slices.

The adapter also calls the generated native ABI for restart operations,
limits, track requests, retarget refusals and selected row, hint and log
decisions. Rust owns the integrated frame, arbitrary game type dispatch,
generic interpolation and codecs, allocation of backing vectors,
unwinding destructors and typed payload storage. Frames must retain and
release interned claims. For Held, `gc_looks_index_batch` updates a
two-bank membership index per band or user set. The general row
directory and Rust frame still use separate storage. See the
[audit response](AUDIT-RESPONSE.md) and [research](research.md).

## Reproducing the checks

Source the coordinator environment. The check takes LASER, LASER_LEAN_CHECK,
K_PIN (or LASER_PIN), EXACT3_PIN and the pinned Rust toolchain from it.
RUST_TREE defaults to EXACT3_BASE for Rust checks. The production build
needs neither. Supply CARGO_TARGET_DIR and LASER_CACHE_DIR to reuse
existing caches. The check otherwise creates temporary ones.
Set BUN to the Bun executable or provide it on PATH. With no override,
the adapter also checks the game's documented per-user install location
using the packageManager version from the Rust checkout.
The Rust registration suite requires that version. Wasm builds need
wasm-ld and the replays use Node. All of these steps are required in
the full check.

| Command | Scope |
|---|---|
| `./check.sh build` | Production library and Lean results on native64 and wasm32 without Rust |
| `./check.sh test` | Harvest the Rust vectors, run three-arm differential checks and execute Wasm |
| `./check.sh` | Also exercise seeded mutations, run the core and session suites through the adapter and write evidence.json |
| `./check.sh scan` | Run the replay and the separate kmutate audit with 40 seeds per production source |
| `./check.sh bench` | Eight pairs of optimized observer traces with 50,000 restores per sample |

Each invocation prints a fresh output directory under CARGO_TARGET_DIR.
A full run writes evidence.json there. Review that file before copying
it to the group for a commit. The harness leaves the checkout unchanged.
For a clean Core checkout the source.revision field names the commit
tested. For an archive or dirty tree this field is null. The check
also records hashes of the Looks inputs, production join, main test
program and clean fixture program. The receipt commit necessarily
follows the tested commit. Use source.revision to reproduce the joins.
The coverage ledger counts newlines as wc -l does. PLAN uses one extra
line per path, which the lead's aggregate restores.
For a focused audit after a test run, use
`python3 -B oracle/scan.py "$output" restarts name_work`, substituting
the directory printed by the run. The audit requires kmutate on PATH.
A full scan emits [mutation-scan.json](mutation-scan.json) in that
output directory. After separate per-file runs in the same directory,
`python3 -B oracle/scan.py "$output" --report` checks the sources and
test joins before aggregating their TSVs. A file without fresh output
keeps the previous result and pin only when the production source,
test input and vector hashes still match. Each sample hash includes the
ordered line, original token, replacement and result of each edit.
Equivalent mutations are documented in [mutation-survivors.tsv](mutation-survivors.tsv).

## Reading the evidence

The check resolves libraries through Cargo artifact messages and uses
the emitted Rust ABI. The scratch overlay retains the original test
bodies. The negative control selects one forwarding entry per process,
returns a fixed value before its K call and requires the corresponding
original test to pass normally and fail with the bypass. Additional controls
replace the answer after K returns for the observer, interpolation,
track deadlines and both directions of the publication codec.
The projection driver compares 64 presentations and their saved copies
in reverse order with the original Rust game. It skips each of the 15
owner calls and separately substitutes each answer after dispatch.
The same game exercises the seven shape bindings, segmented key loans
and typed tracks. The comparisons include keys with pages split inside
the ordinal, nested arrays and an enum with a record field.
The [observer driver](oracle/observer.rs) also challenges both tag and
tick and checks a deliberately substituted Rust answer. An unmodified
Rust observer is the independent reference in the ordinary run.
Rust still supplies custom Data implementations for Publish::new
and Looks::read_publication, the declaration metadata, Debug formatting,
user-defined TrackValue and Lerp bodies, and the integrated frame buffers.
See [NOTES](NOTES.md) for what a K game must provide.

The standalone panic comparison compiles the original private name table
and restart observer beside their K adapters. It compares fourteen refusals
including the capacity panic, two reader overflows, two debug phase
overflows, and the counters and names retained after overflow. It also checks descending serials
and third-slot pruning at and above the history floor through both
observers. The checked log includes an expiry that avoids probing MAX
and one that must probe it.

The generated comparison uses seed 3861. A million cases per byte entry
exercise nested typed payloads, malformed data, ordinal keys, UTF-8 names
and invalid UTF-8. Three additional million-operation streams check the
native directory on insertion, lookup and removal. A separate native
case passes an actual 4,294,967,297-byte UTF-8 string across the
u32 slice boundary. It needs a 64-bit address space. The Rust fixture
uses a zero-filled allocation and writes the two suffix bytes.

Four more comparisons per iteration cover both log cuts and probe sequences,
the reader decision and counter advancement. Refusals include the path,
actual length, limit and unit. The original private limit walker is copied verbatim into the
oracle only. Another million declaration pairs check field order, tags,
IDs, names, variant metadata and capacities. The original Hud reader
also produces one million errors for shape mismatches and a custom
decoder that asks for an extra byte.

The generated easing, track and full-precision samples each use one
million inputs. The first 512 combine both signed zeros, infinities,
a NaN, both signs of the smallest subnormal and one half in all three
float positions. The rest draw arbitrary f32 words. The panic oracle
covers a positive elapsed tick at the fixed-point overflow boundary.
Float results compare NaNs by class and every other result by bits. ProbeScene compares captured
deltas and uses explicit failed-operation statuses. A separate test lends the Looks table to Frames, refuses publication
after interning, checks the committed dependency bank, and retries.
The generic game graph, unwinding and weak references remain Rust observations.

## Size accounting

The twenty-one production sources listed in join have 2,360 lines. The
adapter has 1,587 lines, comprising 1,005 Rust lines and 582 Python lines.
The other harness sources and check.sh have 4,814 lines, including 2,365
lines of K test fixtures. Counts use wc -l and exclude data files,
generated programs and the two intentional compiler failures in repro/.
Only the production sources count as the port.
