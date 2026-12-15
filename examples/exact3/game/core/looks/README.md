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
|function `Owner::ordered_ordinal`|`gc_owner_ordered_ordinal`|Caller value|
|enum `Change` &nbsp; Added, Changed, Removed|`GcChange`|Looks session|
|struct `LookChange`|`GcLookChange`|Looks session|
|function `LookChange::owner`|`gc_look_change_owner`|Looks session|
|function `LookChange::look`|`gc_look_change_look`|Looks session|
|function `LookChange::change`|`gc_look_change_change`|Looks session|
|function `LookChange::value`|`gc_look_change_value`|Looks session|
|struct `Looks`|`GcLooks`|Looks session|
|function `Looks::serial`|`gc_looks_serial`|Looks session|
|function `Looks::reset_serial`|`gc_looks_reset_serial`|Looks session|
|function `Looks::starts_over`|`gc_looks_starts_over`|Looks session|
|function `Looks::restart`|`gc_looks_restart`|Looks session|
|function `Looks::changes`|`gc_looks_changes`|Looks session|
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
|trait `TrackValue`|`GcTrackValue (specialize)`|Caller value|
|function `TrackValue::is_finite`|`gc_track_value_is_finite`|Caller value|
|enum `TrackFault` &nbsp; FloatBoundary, ZeroDurationValue, NonFiniteTarget|`GcTrackFault`|Caller value|
|struct `Track` (value, target, start, phase, ticks, curve)|`GcTrack`|Caller value|
|function `Track::constant`|`gc_track_constant`|Caller value|
|function `Track::ends`|`gc_track_ends`|Caller value|
|function `Track::deadline`|`gc_track_deadline`|Caller value|
|function `Track::at`|`gc_track_at`|Caller value|
|function `Track::at_fraction`|`gc_track_at_fraction`|Caller value|
|function `Track::at_seeded`|`gc_track_at_seeded`|Caller value|
|function `Track::retarget`|`gc_track_retarget`|Caller value|
|function `Track::retarget_seeded`|`gc_track_retarget_seeded`|Caller value|
|module `publish`|`gc_publish_*`|Projection|
|struct `Publication / publish::Publication`|`GcPublication`|Caller value|
|function `Publication::named`|`gc_publication_named`|Caller value|
|function `Publication::shape`|`gc_publication_shape`|Caller value|
|struct `Publish / publish::Publish`|`GcPublish`|Caller value|
|function `Publish::new`|`gc_publish_new`|Caller value|
|function `Publish::name`|`gc_publish_name`|Caller value|
|function `Publish::born`|`gc_publish_born`|Caller value|
|function `Publish::bytes`|`gc_publish_bytes`|Caller value|
|function `Publish::refusal`|`gc_publish_refusal`|Caller value|
|struct `publish::PublicationRefusal` (0, 1, 2, 3)|`GcPublishPublicationRefusal`|Caller value|
|function `publish::list`|`gc_publish_list`|Projection|
|function `Looks::publications`|`gc_looks_publications`|Projection|
|function `Looks::publication_changes`|`gc_looks_publication_changes`|Projection|
|function `Looks::has_publication`|`gc_looks_has_publication`|Projection|
|function `Looks::read_publication`|`gc_looks_read_publication`|Projection|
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

K owns the three-slot restart summary, the packed name directory with
its comparison and shift counts, the preorder declaration walk and
its refusal location, and the scalar track specialization. It owns
the session loan layouts and transfer rules in [NOTES](NOTES.md).
The private projection stores shape IDs and byte spans. A returned
read is a validated span for a caller with a matching shape. Debug
formatting covers accepted records with unescaped printable names.

The adapter uses the generated native ABI at runtime for restart and
name operations, limits, and selected track, hint and log decisions.
Rust still owns the integrated frame, arbitrary game type dispatch,
generic interpolation and codecs, allocation of the backing vectors,
unwinding destructors and projection callbacks. The K session and
projection replay independently of the Rust frame. Frames must retain
and release interned claims. The current row directory lacks the
partitioned spare map. See [research](research.md) for costs and gaps.

## Reproducing the checks

Set LASER, LASER_LEAN_CHECK, CARGO_TARGET_DIR and LASER_CACHE_DIR.
For runs using the pinned Exact3 tree set RUST_TREE to its root and
select the pinned Rust toolchain. Supply KPORT or the two pin variables
COMPILER_PIN and EXACT3_PIN for a checkout without Git metadata.
The Rust tests require the game's pinned Bun. The check prefers the
installed version in the user's .bun-1.4.5 directory when available.

| Command | Scope |
|---|---|
| `./check.sh build` | Production library and Lean results on native64 and wasm32 without Rust |
| `./check.sh test` | Harvest the Rust vectors, run three-arm differential checks and execute Wasm |
| `./check.sh` | Also exercise seeded mutations, run the core and session suites through the adapter and write evidence.json |
| `./check.sh scan` | Run the replay and the separate kmutate audit with 40 seeds per production source |
| `./check.sh bench` | Eight pairs of optimized observer traces with 50,000 restores per sample |

Each invocation prints a fresh output directory under CARGO_TARGET_DIR.
For a focused audit after a test run, use
`python3 -B oracle/scan.py "$output" restarts name_work`, substituting
the directory printed by the run. The audit requires kmutate on PATH.
Equivalent mutations are documented in [mutation-survivors.tsv](mutation-survivors.tsv).

## Size accounting

The nine production sources listed in join have 1,279 lines. The
adapter has 257 lines, comprising 171 Rust lines and 86 Python lines.
The other harness sources and check.sh have 1,690 lines, including 895
lines of K test fixtures. Counts use wc -l and exclude data files and
generated programs. Only the production sources count as the port.
