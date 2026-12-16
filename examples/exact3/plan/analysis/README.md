# exact-plan-analysis

Experimental K implementation of the eleven modules at Exact3 fa6a2bcc.
The interface table maps public Rust names to the K code that implements
them. See [coverage.csv](coverage.csv) for file status, [evidence.json](evidence.json)
for completed checks and [research.md](research.md) for limitations.

## Shared timer limit

[EXPORTS.md](EXPORTS.md) lists the standalone K module for the
`semantics/difftest` due loop. Run `./check.sh shared` with Laser
and its caches configured. It needs no Rust checkout. It checks the
import against the production constant and the committed Rust answer
for values operation 7. The default check also runs this comparison.

## Run

Set `RUST_TREE` to the pinned Exact3 checkout, `LASER` and
`LASER_LEAN_CHECK` to the compiler and verifier, and `LASER_CACHE_DIR`
and `CARGO_TARGET_DIR` to writable locations outside the checkout.
Set `RUSTUP_TOOLCHAIN=1.100.1` and use the pinned workspace's offline
Cargo dependencies. The check uses Bash, Python 3.9+, Node, Git, Rust
and the native and WebAssembly toolchains used by Laser. Set `K_PIN` or
`LASER_PIN` to the compiler commit. The fallback reads Git HEAD in
`LASER_SOURCE`, defaulting to the directory of the Laser executable.
The Rust pin comes from `EXACT3_PIN` or the checkout's Git HEAD.

Run `./check.sh`. The output directory defaults to
`$CARGO_TARGET_DIR/plan-analysis`. Override it with `PA_OUTPUT_DIR`.
The driver creates a temporary child for generated sources, bindings,
binaries and vectors. A full run writes `evidence.json` in the output
directory. The receipt here is a saved copy. The driver leaves the
checkout unchanged. `$SRC`, `$WORK`, `$LASER_SOURCE` and `$PA_RUSTC` in
recorded commands denote this directory, scratch, compiler checkout
and resolved Rust compiler. `PA_JOBS` controls simultaneous suites and
defaults to one. The six local base copies must match the newest
published snapshot under `examples/exact3/base`. Set `PA_BASE` to that
directory when checking a detached copy of the crate. The production
join needs neither the published snapshots nor Rust.

Run `./check.sh page reads` or `./check.sh integrated` for focused checks.
They leave the full receipt alone. Run `./check.sh bench` to write
`bench.csv` in the output directory. It records eleven paired million-call
samples of page decoding and background selection. The harness alternates
execution order, uses the same inputs and compares counts for each pair.

A production build only needs the committed K sources, Python and Laser.
From this directory, with a scratch TMPDIR, run

```sh
python3 join.py > "$TMPDIR/analysis.lsrk"
"$LASER" verify "$TMPDIR/analysis.lsrk" --lean --json
"$LASER" build "$TMPDIR/analysis.lsrk" --release --lean --static-lib "$TMPDIR/libanalysis.a"
```

The order file selects the production authority. Only the test and
development builds substitute linked.lsrk. The join removes import
directives and selects the single referenced constant from the
unchanged seam request source. All other listed declarations join in full.

## Boundary and ownership

The caller lends an immutable plan, code, strings and facts for one call.
The analysis never mutates the plan. K owns traversal, the scratch cursor,
temporary collections, the ordered result and refusal. Only a successful
return publishes the result prefix. Insufficient capacity discards the
candidate and allows retry with fresh storage. A trap discards the whole
call with unknown work. The caller releases its loans and owns returned
copies. A device purpose and a surface name borrow the validated input.
There are no suspended jobs. The Rust adapter converts representations
and supplies backing storage. Generated bindings are build output.

| Rust module and public items | K counterpart and owner |
|---|---|
| lib TIMER_FIRE_LIMIT | PA_TIMER_FIRE_LIMIT in ROM and [pa_timer_fire_limit()](shared/timer.lsrk) for K callers |
| midi SOURCE, FIELDS, PORT_FIELDS, SENT_FIELDS and transport SOURCE, FIELDS | PA_MIDI_* and PA_TRANSPORT_* in ROM |
| orientation WORDS, ORIENTATIONS, ALL, types | PA_WORDS, PA_ORIENTATIONS, PA_ALL, pa_orientation selects mask |
| press_writes_router_at, press_writes_router | pa_press scans the first handler at a site or all handlers |
| type_zero, resource_placeholder | pa_zero, pa_placeholder own the candidate value |
| page reexports SOURCE, FIELDS, NAVIGATION_TYPES, GPU_TIERS, Page, default, from_bits, bits, in_background, gpu_tier, navigation_type, visibility_state, field | PLAN_PAGE_* constants, PlanPage, plan_page_* and pa_page projections of the caller's word |
| canvas_performance SOURCE, MAX_BYTES, NUMBERS, STRINGS, validate | PA_CANVAS_* and pa_canvas own the metric vocabulary and first diagnostic |
| delivery SOURCE, FIELDS, refuse_analysis, production, development_admitted | PA_DELIVERY_*, pa_refuse, pa_production, pa_admitted own metadata parsing |
| delivery BuildAuthority, PRODUCTION, development_linked, is_development | PA_PRODUCTION and pa_authority in both builds, pa_development_linked only in the development link |
| delivery Delivery, default, field, with_compat | pa_delivery owns default, projection and updated copy including executor and interpreted lists |
| device Device, DEVICES, DeviceGrant, is_device_line, device_grants, granted, keeps_no_answers, permissions_policy | PA_DEVICES immutable platform columns and rules, pa_device_line, pa_device owns ordered grants, errors, predicates and feature union |
| rows repeated | pa_repeated owns ancestry cursor |
| row_deps Input (Slot, Derive, Resource, PendingResource, PendingMutation, FailedResource, Clock), RowDependencies (inputs, outer_frames, opaque), row_dependencies | pa_dependencies owns tagged sorted set, depth mask, opaque flag and pending work |
| surface_record SOURCE, MAX_BYTES, HOST_FIELDS, oversize, answer, surface_name, decode, decode_published, keep_signature | PA_SURFACE_*, pa_oversize, pa_answer, pa_surface_name, pa_decode, pa_signature own parse, path and value construction |
| tools check, sends | pa_check and pa_sends own validation and instruction scan |
| viewport SOURCE, FIELDS, InvalidViewport, Viewport, default, sized, validate, field | PA_VIEWPORT_*, pa_viewport and pa_field construct and project facts, invalid status on refusal |
| viewport Fold, FLAT, validate, even_segments | pa_fold and pa_segments own grid validation, geometry and row-major output |
| viewport Preferences, NONE, from_bits, bits, color_scheme | pa_preferences canonicalizes the caller's word, pa_keyword supplies scheme |
| viewport Posture, from_keyword, from_bits, keyword, Update, DisplayMode, Pointer, Hover, Gamut, Contrast and their keyword methods | pa_viewport operations 7 and 8 and pa_keyword own enum tags and CSS vocabulary |
| viewport_reads Constant, Comparison, Media, both holds methods | tagged scalar, fact and opcode, pa_holds and pa_query own comparison and CSS text |
| viewport_reads Reads, default, of, of_codes, any, reads, key, comparisons_for, media_for, media | pa_reads owns operand stack, reachable bodies, comparison order and whole flags. pa_project owns fact filters and output |

## Call contract

The exported `pa_*` entries take an operation number, a byte loan,
a mutable output byte loan and mutable u32 scratch. Scalar entries are `pa_background`, `pa_fits`, `pa_authority` and
the development-only `pa_development_linked`. A returned length publishes
that many bytes. `PA_FULL` (u32::MAX) discards the candidate and requests
a fresh loan. The adapter starts at 128 elements per loan and doubles
both lengths on retry, capping the final growth at u32::MAX. A separate
test covers growth at 1 GiB and 2 GiB and exhaustion at u32::MAX without
allocating those buffers. `PA_RANGE` (MAX − 1) and
`PA_LIMIT` (MAX − 2) are terminal index and capacity refusals. The
adapter raises a panic for either. `pa_fits` checks wide lengths and
products before conversion. Rust uses checked conversions when packing
the input. The code assumes enough host memory to allocate each loan.

The input is a typed internal interface. The caller supplies UTF-8 strings,
legal enum tags, bounded table spans and an acyclic plan ancestry. The ABI
does not authenticate arbitrary serialized plans. Each operation's exact
carrier is in oracle/adapter. The plan directory uses 24 little-endian u32
slots, including the router, table offsets, extent and selected argument.
Code, string, field and type indices remain owner-relative. Raw placeholder
text passes through plan_utf8. The value wire stores a one-byte discriminant,
little-endian payloads and counted child sequences. Each oracle vector
starts with operation, input length and answer length as u32, then the
input and answer bytes. The top operation bits 10 and 01 in the
`.panic` files select PA_RANGE and PA_LIMIT respectively. They are
removed before dispatch. K and Wasm compare the complete ordered result.
Grid coordinates compare NaNs by class. Both implementations normalize
these outputs to a quiet NaN before comparison. All other floating-point
results compare by bits, including signed zeros.

Grid operation 3 wraps multiplication and operation 10 checks overflow.
The binding sets pa_overflow_checks with rustc's -C overflow-checks=yes.
The driver also builds stock and adapted code with debug assertions off
and overflow checking on, then with the two settings reversed. In the
wrapping case the low word selects the single-cell shortcut.
Enumeration uses the full u64 product. Append an
optional little-endian u64 start cell to the 32-byte input. A leading
byte of 2 means more cells follow the current page of 1,024. A leading
zero ends the result and 1 introduces the diagnostic. The Rust caller
assembles the pages and still needs memory for the final Vec.

| Entry | Operations in order starting at zero |
|---|---|
| pa_page | unpack, pack, background, field, GPU tier |
| pa_viewport | unpack preferences, pack, field, segments, validate, fold, keyword, posture name, posture bits, sized or default, checked segments |
| pa_device | grants, line, granted, forget, policy, platform data |
| pa_delivery | refuse, production, admit, default, field, with compatibility, authority, size guard |
| pa_values | canvas, zero, placeholder, signature, name, size message, orientation, timer, canvas limit |
| pa_scans | global press, sends, repeated, row dependencies, site press |
| pa_surface | absent, supplied, published, answer, size guard |
| pa_check | tool arguments |
| pa_reads | all code, selected code, default |
| pa_project | any, reads, key, comparisons, named media, all media, holds |

## Integration scaffolding

Rust supplies public types, constant representations, lifetimes, standard
derived traits, immutable projections and backing allocations. The adapter
converts the committed output into the requested Rust representation.
Fold::FLAT and Preferences::NONE are literal representations of the K
defaults. The test generator retains the original test source, copies
declarations with a guard against bodies and links exact-plan-kernel-helpers
against the replacement library.

### Const and runtime authority

One adapter supplies both Rust const methods and the runtime interface.
K defines the development constructor in linked.lsrk. Production omits it.
Both link modes define pa_authority. K also decides development admission
when it processes the compatibility receipt.

Stable Rust cannot call native code in a const expression. The adapter
therefore executes these two K exports as Wasm in both contexts.
oracle/wasm_exports.py locates the named exports in the actual Laser
modules and copies the original function bodies byte for byte. It never
evaluates them. oracle/const_wasm.rs is a small interpreter for leaf
functions using i32 local reads, literals, equality and a result store.
It rejects unsupported instructions. The instruction bytes and direct
Node comparison counts are in evidence.json. There is no stored answer
table. Rust only converts between the returned tag and the private enum.

oracle/const.rs compares the same calls in const declarations and at
runtime with stock Rust. The normal runtime path fetches instructions
through black_box. To check for skipped execution the probe injects Wasm
unreachable into each body. Calls through the genuine methods must trap.
A second copy with direct Rust answers must fail this execution check.
Both configurations also substitute a valid Wasm store of the opposite
tag and require the public method to expose that change.

### Native entries

The check wraps the other runtime entries before appending the original
tests. A thread-local call count advances after a successful ABI return.
Each entry must reach K. In the probe build the first call also injects
a return of its own correct answer with no ABI call. The same guard must
reject this bypass. A second call with the original inputs replaces one
successful K result with different, decodable bytes before the adapter
reads them. The public answer must change. The control calls K again and
returns the cached original answer. The same comparison must reject it.
The two observed sets of refusals must each equal the generated entry
list. Probes run once per entry per thread in the instrumented build.
The stock comparisons use the unaltered return values.
The driver checks the path, completion status and individual test outcomes
in each version 2 Laser test report, including negative tests.
The release generator runs against both implementations in one process.
See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for the grammars, boundary
results and remaining limits.

| Scaffolding | Physical lines |
|---|---:|
| Rust adapter including shared input codecs | 1,072 |
| Rust oracle and drivers including 55 lines of Wasm execution support | 2,721 |
| Python check, integration and audit scripts in oracle | 738 |
| Production join helper | 47 |
| JavaScript Wasm replay and scalar checks | 40 |
| K replay and private tests | 300 |
| Hand-seeded mutation table | 92 |
| Shared timer check and K import test | 41 Python, 5 K |
| Shell driver | 10 |

## Supplementary audit

`./check.sh` includes the permanent 93 negative tests. The larger
`kmutate` campaign uses a separate Pilot driver linked to the compiler's
own release libraries. Set `PA_PILOT_RUSTC` to the compiler used to build
those libraries (Rust 1.93.1 for this run). This compiler builds only the
Pilot driver. Exact3 is always built with Rust 1.100.1. If needed, set
`PA_LASER_DEPS` to a directory with one release rlib each for
laser_syntax, laser_ir and laser_pilot and their dependencies.

With `kmutate` on PATH and `PA_AUDIT_DIR` set to an empty scratch
directory, run the following commands from this directory.

```sh
python3 oracle/audit.py reader.lsrk row_deps.lsrk
PA_PILOT="$PA_AUDIT_DIR/pilot" python3 oracle/reach.py > "$PA_AUDIT_DIR/reach.tsv"
```

Pass only the files whose K or vectors changed. The audit runs
`kmutate` with `--max 40 --jobs 2` and the default seed. The fast stage
joins the affected suites and checks their committed Rust vectors
and private tests in Pilot. Survivors also run the affected vectors
on Wasm. Production delivery must deny development authority.
The [counts](oracle/kmutate-counts.tsv) bind each sample to its compiler,
source and SHA-256 digest of the K sources, vendors, vectors, private
tests and replay scripts. The full check verifies the current samples
and checks every surviving change has a recorded reason. Older samples
name their historical source revision and pin. They are excluded from
the current sample count. The check never runs an automatic sweep.
See [individual results](oracle/kmutate.tsv)
and [equivalence arguments](mutation-survivors.tsv). After confirming each
unchanged suite, the separate [entry check](oracle/reach.tsv) inserts an
out-of-bounds read into one function at a time in scratch and requires an
observed Pilot trap. It measures entry, without claiming branch coverage.
