# Game core content

This is the content group's interface in the ordered game core join.

## Build and evidence

Run `./check.sh` here with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE as in PORTING.md. A clean run builds the
joined library for native64 and wasm32, checks Lean, rebuilds the Rust
oracle offline, compares the committed vectors and runs the Cargo suites
on a scratch copy. The first output line names the directory with the logs.
The fresh evidence.json is in that directory. Compare it with the
committed receipt and copy it here explicitly when renewing evidence.
Use the compiler environment's K_PIN and EXACT3_PIN and the reference
toolchain. The Cargo tests expect the Bun version in package.json on
PATH, in the standard versioned home directory or in BUN_BIN_DIR.
The tests in the copy remain unchanged. The four harvest modules append
accessors to additional copies for fixture access. Each committed vector
line ends in a vertical bar, including lines with empty byte fields.
The adapter and native reference streams are also compared byte for byte.

The generated oracle uses the stock rlib. Each of the original five comparisons runs
one million times with seed `81d0da7391fc309b`. The command comparison
checks full UTF-8 diagnostics, including nested array and field paths.
Look-part decoding compares error kind and offset, digest and round trip.
Look-part admission compares the refusal code or successful decode count.
Two more comparisons check closed primitive codecs and key membership.
Another million seeded cases compare the closed Style value against
stock Data::decode, including the exact error offset, and check its
bytes against Data::encode after replacing a held value. The same
inputs also compare the new listing-based event decoder with the
decoded word or refusal. oracle/loads.rs uses seed 6ba0379f13df2519 for
one million lifecycle saves. It compares all ten observations on a
successful restore, E0492 for a missing pending digest, and rejection
of truncated and extended saves. The fixture maps malformed saves to
a single status. It does not claim the full Save error surface.
Three further million-case runs use seed `c98df1426a7051b3` in
oracle/owned.rs. These compare the setup and current words with stock
Data, a sealed Blob with an encoded byte vector, and the digest of
its canonical bytes with the stock Hasher. Refusals include malformed
argument lengths and undersized output buffers.
The extra 6,272-case endpoint matrix compares retained command bits,
acceptance and complete text. It includes both signed zeros, infinities,
NaNs and subnormals for both real widths and both extent parameters.
Canonical game codecs compare bytes after encoding. The decimal writer
matches Rust's `NaN` spelling and distinguishes the two signs of zero.
The refusal matrix compares 45,056 messages with stock constructors,
including Unicode and NUL, and retries each one byte short. A separate
100,000-step seeded session trace compares queue state with VecDeque.

The wire provider in oracle/providers.py supplies the Game Data
definitions used by shared/argwire.lsrk, including gd_describe. The
provider check also compares the lead's three base files with the newest
published snapshot by content. This group has no separate base copies.
In the command replay, edge_nodes and edge_command pair a second stock
description with 52 numeric, wrapper and enum cases. No NaN payload is
compared as a floating result. The public refusal text is compared
exactly. The endpoint matrix also checks the unchanged input bits.

The fragment vectors retain the stock typed arguments and the body of
Refusal::write after the zero marker. For each of 45,056 constructor
calls the native comparison tries both the full development sentence
and empty delivery text, once a byte short and once with exact space.
The adapter receives the typed arguments directly as tag and value
pairs. It supplies the original static strings and constructs Rust
Argument and Fragment objects for the public interface.

The overlay discovers the K calls in the installed adapter and closed
fixture. The positive trace must contain every discovered binding. On
separate runs each binding returns an incorrect answer before the K
call, then after a successful call. The control checks the binding's
own marker and requires a changed result or a failed original test.
The Cargo-only paths use the original exact test names. There is also
one whole-adapter bypass. See `adapter_entries`, `detected_skips` and
`detected_replacements` in the receipt. Four independent Cargo controls
bypass History publication, setup argument decoding, load argument
conversion and resource hashing. Run `repro/substitute.sh WORK` with the printed work directory
to replace successful answers while keeping the K calls in place.
The K probes under repro are excluded from both joins.

Use `./check.sh build` without a Rust tree. Use `./check.sh bench` to print
the nine raw pairs for 20,000 content hashes per sample. Use
`oracle/sample.sh` for the additional kmutate sweep, default six seeded
edits per implementation file with two workers. Set SAMPLE_SIZE and
SAMPLE_JOBS to change those bounds. SAMPLE_SEED defaults to 1. The sweep writes TSV logs under
CARGO_TARGET_DIR and checks the unmodified copy first. It reuses the
production provider definitions needed by content. The main check tests
each targeted edit in a separate copy of the affected K functions.
Equivalent changes in roots.lsrk, look_read.lsrk, tracking.lsrk and command_value.lsrk can make
the supplemental sample exit nonzero. See mutation-survivors.tsv and the regression case
for empty values in oracle/limits.lsrk.

Reproduce the additional sample for this review with

```sh
SAMPLE_SIZE=6 SAMPLE_JOBS=2 SAMPLE_SEED=43 ./oracle/sample.sh builder.lsrk scopes.lsrk decoding.lsrk restore.lsrk catalog.lsrk
```

The fast command tests the affected K declarations, including the
lifecycle saves from stock and the empty and malformed directory cases. Only accepted edits proceed to the full
vector suite for that build. The sample hashes the exact K inputs,
including the provider projections, the native owner and the scripts
and vectors in oracle. oracle/sample-12-inputs.tsv records the pin and
SHA-256 for each file. The last step of check.sh uses repro/sweep.py to
reconstruct those inputs. It prints a cached count only when all five
digests and compiler pins match. A surviving mutation needs a matching
file, line, change and reason in mutation-survivors.tsv.
The 257 targeted checks run in the full replay.

### Bake delivery and fallback checks

With the Rust wasm32-unknown-unknown standard library installed, the
check compiles the original and adapted LookBake and look_bake definitions
with debug assertions off. A fixture supplies matching, mismatched and
absent bakes and counts calls to describe. The adapter calls the actual
Wasm K request through a module import. The check compares the Rust
results and layout and verifies the request arguments. If the target
library is absent, the check reports zero Rust release requests.
With the target installed, Cargo also type checks the adapted core
library in release mode for wasm32-unknown-unknown. The check records
this separately from the runtime comparison in evidence.json.
The K Wasm delivery checks always run. When the target is present,
`oracle/adapter/game.py` also builds a typed game against stock and
adapted core. The second game imports the generated Wasm provider, scope,
request and completion calls. A bridge copies slice descriptors, bytes
and results across the two memories. All three scopes must read their
row type's constant and retain no development dependency. Each of the
twelve calls is required. The game still supplies the Data decoder.

The native harness asks for an asset using two game descriptions.
The matched description succeeds and the stale one gives E0752. Both
corresponding Cargo tests must call the request and validation bindings
in order. Returning the stock answer without entering K fails the marker
check in skip.py and the named witnesses in evidence.py.

## Ownership and scope

K owns the following work at the adapter boundary. The remaining Rust
work is excluded from the ported behavior.

| File | K called at run time | Rust or other owner |
|---|---|---|
| authoring | Lifecycle Blob and Seen metadata, listing order, eligibility and diagnostics, resource classification, numeric wrapper classification, command tool iteration, extent and default validation and full diagnostic text, duplicate command checks, column sort selection, node encoding and interning index, tool and key expansion, canonical writer, export and digests with or without names | Game declarations, reflection, derive, construction of the public object graph and delivery of host errors |
| authoring/command_value | Complete byte walk, path and offset, integer bounds, real comparison, shortest decimal output and exact error text | Adapter packs borrowed descriptions and returns the UTF-8 bytes as a String |
| content | Separate sealed and current four-byte arguments on load, canonical resource digest from a detached payload, computed and supplied registration descriptors, setup request order, hook selection, failure handling, stage counters, source add, digest, collision, lookup and enumeration, distinct start and pending byte limits, start selection, digest and canonical checks, edit eligibility, order, free slot reuse, queue storage, due prefix, seeded registration flag, refusal text, ordered typed arguments and receipt bytes | Rust retains Rc roots, callbacks, typed decoders, load and setup closures, session publication, world setup counter, typed Fragment delivery, fault effects and live game payloads |
| look_read | Description request, bake validation, provider and scope choice, declaration and identity, lookup, dependency routing and deduplication, native failure messages, decode or clone request and completion | The game supplies constants and typed Data methods. The host performs the requested operation, retains the mixed dependency list and raises the scope error |
| look_rows | Closed Style storage, look refusal text and receipts, directory insertion, replacement and spelling collisions, change comparison, retained packed transport, decode cursor, unpack and pack, digest, work counts, header, duplicate readers, row order, key, reader lookup and canonical comparison | Game payload codecs, typed Rc table, type names, reader closures and publication in the simulation |

The standalone K session additionally supports detached initialization,
reuse on restore, stable admission, work counters, the Blob makers and
resolver variants, and u32 publication to the world pool. The K look part
reader supports the primitive codecs, byte vectors, the low-bit fixture and
text. Those specializations have direct K tests. The adapter does not
replace arbitrary game functions with fixture-specific implementations.
The live session lends an array of generated `GcContentQueued` records.
K edits its `GcContentWindow` and chooses a root handle on every insertion,
lookup and due transfer. The host retains the corresponding open typed
resource. K reads LookPart rows directly from the validated transport.

The standalone build also uses History's actual apply and restore-input
declarations. The unmodified no-content checkpoint test must call
`gc_history_apply_next` and fail without it. The separate `oracle/history.py`
replay checks the provider's checkpoint open, load and commit functions
on three stock cases. This is History coverage for one assigned test.
Typed checkpoint storage remains with that provider's Rust host.

A per-thread trace in the generated bindings records every distinct
Content binding reached by each named Cargo test thread. The receipt
lists each test's first call and separates the Cargo binding set from
the additional reference harness on the main thread. A passed case without a call is reported
separately. This evidence does not establish that all paths use K.

The caller supplies exclusive storage for the call. K lays out the
directory, canonical bytes, scratch stack and session table and selects
the live prefix. Scratch belongs to the operation, including on failure.
Discard a detached candidate on failure or trap. The host owns allocation,
retention and release of its backing buffers. See NOTES.md for the handoff.

### Ordinary game binding

`ordinary.lsrk` binds shared game tag 2 to Ordinary, with codec tag 2
for the single u32 field of its Args record. Setup validates the input,
fills the registered Blob and keeps its original size. The K argument
queue admits the edit before tick. The driver reports tick, live byte
count, sum and current argument on each observation, and returns the
actual Blob. The test corpus includes zero, one, seven and 64 bytes.
It compares the original game with the closed binding for 12 observations
per size. A later edit must leave the Blob intact. The computed games
and NoContentSetup have distinct behavior and keep their own tests.

`registered.lsrk` uses that same game tag for registration. The caller
lends the originating package and module name plus the compiled core
and game list descriptors. K binds the two lists, checks IDs and counts,
chooses the tick rate and page size, and emits the wire shape of Args.
The authoring bridge uses that shape and the ordered list IDs. The
wire format omits names, so the caller supplies the original derive's
record name and the compiled field spelling. The full description digest
must agree with the unmodified game's description. The shared body
registers Blob as a regular resource. It has no computed maker.

The closed operations run in the additional reference harness with
an explicit binding. Their presence under `harness_bindings` gives
no Cargo runtime credit. The unmodified Cargo tests still exercise
the generic adapter. They call `gc_content_setup_word` before passing
a four-byte value to a registered initializer and use the shared
codec on both words when loading. Only the closed binding assumes
those bytes represent Args.bytes. The generic bridge preserves all
32 bits and leaves type checks to the actual game's decoder.

### Explicit game bindings and look dependencies

The lifecycle list binds its two registered resources to the published
Blob and Seen body keys. K validates each ID, builds its declared Shape,
reads the field and About records, and emits the wire header and names.
The adapter converts them to Description nodes in the actual game build.
The stock comparison covers the entire export and digest. Other lists
retain their original constructors.

For Style, the adapter lends keys and scalar inputs to gc_content_style_rows.
A GcHeldDirectory owns the sorted values and spelling pool during
construction. K packs the resulting directory with Game Data's writer.
Each bound loan reads its span through gc_content_decode_style. All
slots share a single typed conversion function. The 8 and 64 row histories
compare presentation work and require one rendered value to change.
The resource and Style bindings run in the additional reference harness.

At a development read the adapter projects the existing Look triples for
the active or outside bank. The shared Reads recorder applies the fault
mask and suppresses duplicates. Only its new entry crosses back to the
mixed Rust recorder. The native refusal bridge preserves borrowed and
owned argument variants. The oracle compares text and receipt bytes
for E0751 through E0754. The delivery panic bridge remains in Rust.

### Published providers

The standalone import check builds the five production files in
oracle/published.sh against their own sibling modules. For the joined
library, oracle/providers.py uses the same shared declarations and the
lead's generators for the save parser, capture operations and publication
name table. Selection ignores comments so documentation links do not
pull unrelated providers into the library.

* restore.lsrk reads the lifecycle save, extracts the sealed digest,
  prepares the supplied Blob and its pending edit, and installs them.
  The input history supplies the pending triple. The saved claim and
  its digest survive admission together. The test compares the digest,
  length and byte checksum before and after the edit and after restore,
  plus the resolution count. The closed slot is retired before return.
* builder.lsrk interns projected nodes and appends asset declarations
  to a shared build before export. Existing prefixes can include edits
  to the public Description. Revalidating all references on export
  would change the behavior of edited descriptions.
* catalog.lsrk binds the game-provided shape to its node on the checked
  tool pass. The first eligibility pass preserves the whole-list error
  order. The derived Core description shape is separately registered
  and exported through the publication directory.
* decoding.lsrk uses the checked listing and canonical decoder for
  explicitly bound named and positional Style records. The event word
  plus one represents success, including u32::MAX. Zero means refusal.
  The custom Counted decoder remains a game callback.
* scopes.lsrk passes the admitted scope through LookBake and reads it
  with the original row loans. Custom unsorted directories retain
  Rust's digest-only admission and binary search behavior. A development
  override takes priority. Delivery reads the type's own constants.

### Reuse of supplied roots

During load, Rust projects the initial resource IDs, digests and slots
into a temporary GcContentQueued array. K filters that array against
the supplied hooks, compacts it and orders the prefix so the last
insertion for a repeated ID and digest wins. Only that prefix goes
to gc_content_latest. The root field indexes the original host values.
The adapter still owns the typed Rc lifetimes. The stock reuse row
exercises alternating initial and queued digests in both modes.

### Argument and payload ownership

`oracle/imports.sh` exercises the shared providers through sibling
imports. It creates a temporary directory in this writable group to
link the original provider files and removes the links on exit.
Two entries import the lead's separate Game Data projections.
The test requires both entries to complete successfully. Production
uses the shared join and the lead's Game Data error projection.
Content maintains no shared declaration.

In the Cargo adapter, the save reader lends two four-byte spans to
`gc_content_argument_words`. K creates the sealed state, admits the
current value, copies the capture and emits both words. The game
decodes each returned span. Other argument shapes still go straight
to the game. For `value_digest` the resource codec supplies canonical
bytes. `gc_content_owned_digest` owns the temporary byte root and
hashes its live span. On reservation failure K hashes the original
span. The concrete world resource stays with Rust.

The closed game also has a native owner in `native_owner.lsrk`.
It builds separately with `--owner GcLiveSeal`. Its source projection
uses the lead's shared declarations and the same Blob maker and hash
as the group join. GcBlobMaker runs against setup arguments or an
identity resolver with a supplied digest. GcSealedSlot owns the digest
and immutable root together. The owner holds the argument state and claims
on one sealed resource per sharing domain across calls. Its opaque
indices refer to immutable snapshots or game views. Releasing a view
invalidates that index. The last claim releases the Blob. Destroying
the owner reclaims its arenas. The method table exposes no byte writes.
This specialization admits one decoded input per call and keeps no
pending inputs between calls. It does not expose a typed World borrow.

The independent host runs three NoContentSetup and eight Blob histories,
100,000 seeded operations, ten bypasses and ten replacements covering construction and
all eight methods. The portable replay appends a driver to the same
owner source and runs all eleven histories in three-arm tests and
Wasm. One invocation owns the lifetime of each sharing domain.
The native owner is separate from the Cargo adapter. The adapter's runtime
trace determines which behavior has rung 3 evidence.

## Reading the evidence

The table below maps the interface, including specializations exercised
only by K tests. The Cargo runtime claim is limited to the entries named
in `rung3.cargo_bindings` in evidence.json and the behavior those calls
exercise. `harness_bindings` lists calls by the separate oracle program.
The full core and scene suites are followed by the library,
development and look_part targets of exact-game-scene-text. These
unmodified tests must call the declaration, extent, command payload,
error text and look-part unpack bindings. See targeted_dependent for
the test names. Numeric classification runs inside the K extent walk.
The standalone numeric_kind binding is covered directly by the oracle.
An unobserved binding receives no Cargo credit. A helper with no test
execution has only build evidence at rung 1.

* The Cargo source path uses `gc_content_hash` and
  `gc_content_add_seeded` for add. K tests use the combined wrapper
  `gc_content_add`. The closed session's source and work accessors,
  duplicate switch and construction count have direct K tests. The
  adapter preserves the live Rust roots, flag and construction counter.
* The game supplies its baked listing and row constants. The standalone
  projections of those constants and `gc_authoring_authored_bake` are
  tested in K. Runtime admission uses `gc_content_validate_bake`.
  This invokes `gc_calls_look_bake` and passes its scope to the reader.
  Digest without names calls the K writer with names disabled and then
  the K digest. The combined K helper also replays the Rust digests.
* The adapter uses `gc_content_install` for set. It uses
  `gc_content_part_header`, `gc_content_readers`, `gc_content_part_next`
  and `gc_content_canonical` with typed game callbacks for admission.
  The explicitly bound Style reader calls `gc_content_decode_style`.
  `gc_look_rows_set` and `gc_look_part_read` are separate K paths
  with fixed and generated tests. Work is charged in K and the Rust
  getter reads the stored counts.

## Interface by source

A description consists of the header and the word arrays below. Text
spans carry a low u32 offset and high u32 length. The command reader
projects the same nodes into six-word rows and tag/child pairs. Traits
are specialized as data and plans. The last four rows are re-exports
whose generic implementation belongs to game data.

| Rust item | K counterpart | Owner | Definition |
|---|---|---|---|
| module `authoring` | `gc_authoring_*` | Description | src/authoring.rs#1 |
| trait `authoring::LookRow` | `GcAuthoringLookRow (specialize)` | Description | src/authoring.rs#16 |
| assoc const `authoring::LookRow::BAKE` | `gc_authoring_look_row_BAKE` | Description | src/authoring.rs#18 |
| trait `authoring::Authored` | `GcAuthoringAuthored (specialize)` | Description | src/authoring.rs#26 |
| function `authoring::Authored::list` | `gc_authoring_authored_list` and `gc_content_tool_rows` | Description | src/authoring.rs#28 |
| assoc const `authoring::Authored::BAKE` | `gc_authoring_authored_BAKE` | Description | src/authoring.rs#30 |
| function `authoring::Authored::bake` | `gc_authoring_authored_bake` | Description | src/authoring.rs#32 |
| trait `authoring::Listing` | `GcListing` and `gc_content_checked_tools` | Description | src/authoring.rs#38 |
| function `authoring::Listing::params` | `gc_authoring_listing_params` | Description | src/authoring.rs#43 |
| function `authoring::Listing::rows` | `gc_authoring_listing_rows` | Description | src/authoring.rs#45 |
| function `authoring::Listing::looks` | `gc_authoring_listing_looks` | Description | src/authoring.rs#47 |
| struct `authoring::Declared` (name, kind, code, path, facts, file, line) | `assets, 7 words per declaration` | Description | src/authoring.rs#61 |
| function `authoring::describe` | `gc_content_registered` for Ordinary, `gc_authoring_describe` | Description | src/authoring.rs#80 |
| constant `authoring::FORMAT` | `GC_AUTHORING_FORMAT` | Description | src/authoring.rs#97 |
| struct `authoring::Description` (format, hz, chance, lists, columns, tools, nodes, assets) | `GcBuildDescription` and `GcAuthoringDescription` | Description | src/authoring.rs#104 |
| struct `authoring::Asset` (name, kind, code, path, facts, file, line) | `GcBuildAsset` | Description | src/authoring.rs#124 |
| struct `authoring::Listed` (id, path) | `lists, 2 words per entry` | Description | src/authoring.rs#140 |
| struct `authoring::Column` (id, list, name, short, sort, node) | `columns, 6 words per entry` | Description | src/authoring.rs#150 |
| enum `authoring::Sort` &nbsp; Saved, SavedByEngine, Derived, DerivedByEngine, Look, Resource, Content | `gc_content_sort, column word 4` | Description | src/authoring.rs#164 |
| struct `authoring::Tool` (role, node, path) | `tools, 3 words per entry` | Description | src/authoring.rs#178 |
| enum `authoring::Role` &nbsp; Args, Input, Params, Row, Look, LookKey, Commands | `tools word 0` | Description | src/authoring.rs#186 |
| enum `authoring::Node` &nbsp; Leaf (0), Str (0), Seq (item, cap), Array (item, n), Option (0), Record (0, 1, 2, 3), Enum (0, 1, 2), Hint (node, extent, step, group, kind) | `nodes, 9 words per entry` | Description | src/authoring.rs#200 |
| enum `authoring::Form` &nbsp; Named, Positional, Unit | `record node word 3` | Description | src/authoring.rs#240 |
| struct `authoring::Member` (tag, name, node, defaulted, default, unit) | `members, 6 words per entry` | Description | src/authoring.rs#259 |
| function `authoring::Description::numeric_kind` | `gc_authoring_description_numeric_kind` | Description | src/authoring.rs#404 |
| function `authoring::Description::check_command_extents` | `gc_content_command_tool`, `gc_authoring_description_check_command_extents` and `gc_content_extent_text` | Description | src/authoring.rs#419 |
| function `authoring::Description::commands` | `gc_authoring_description_commands` | Description | src/authoring.rs#466 |
| function `authoring::Description::declare` | `gc_authoring_description_declare` | Description | src/authoring.rs#481 |
| function `authoring::Description::digest` | `gc_authoring_description_digest` | Description | src/authoring.rs#498 |
| function `authoring::Description::export` | `gc_content_build_export` | Description | src/authoring.rs#505 |
| function `authoring::Description::unchecked` | `gc_authoring_description_unchecked` | Description | src/authoring.rs#515 |
| function `authoring::Description::digest_without_names` | `gc_authoring_description_digest_without_names` | Description | src/authoring.rs#524 |
| function `authoring::Description::check_command_value` | `gc_authoring_description_check_command_value` | Description | src/authoring/command_value.rs#42 |
| struct `Content` | `GcContent` | Source or session | src/content.rs#11 |
| function `Content::seed_duplicate_resolutions` | `gc_content_seed_duplicate_resolutions` | Source or session | src/content.rs#36 |
| function `Content::world_constructions` | `gc_content_world_constructions` | Source or session | src/content.rs#42 |
| function `Content::add` | `gc_content_add` | Source or session | src/content.rs#46 |
| function `Content::each` | `gc_content_each` | Source or session | src/content.rs#53 |
| function `Content::add_seeded` | `gc_content_add_seeded` | Source or session | src/content.rs#71 |
| struct `ContentWork` (setups, makers, resolutions, decoded, hashed, encoded) | `GcContentWork` | Source or session | src/content.rs#79 |
| function `Registration::computed` | `gc_registration_computed` | Source or session | src/content.rs#270 |
| function `Registration::supplied` | `gc_registration_supplied` | Source or session | src/content.rs#285 |
| function `Registration::content_seeded` | `gc_registration_content_seeded` | Source or session | src/content.rs#367 |
| function `Sim::content` | `gc_sim_content` | Source or session | src/content.rs#522 |
| function `Sim::content_work` | `gc_sim_content_work` | Source or session | src/content.rs#592 |
| struct `authoring::LookBake` | `GcAuthoringLookBake` | Bake | src/look_read.rs#6 |
| function `authoring::LookBake::new` | `gc_authoring_look_bake_new` | Bake | src/look_read.rs#14 |
| function `authoring::LookBake::description` | `gc_authoring_look_bake_description` | Bake | src/look_read.rs#24 |
| function `authoring::look_bake` | `gc_content_describe_request` and `gc_content_validate_bake` | Bake | src/look_read.rs#29 |
| function `GlobalOut::look_row` | `gc_global_out_look_row` | Bake | src/look_read.rs#80 |
| function `Out::look_row` | `gc_out_look_row` | Bake | src/look_read.rs#97 |
| function `ViewTick::look_row` | `gc_view_tick_look_row` | Bake | src/look_read.rs#103 |
| struct `LookRows` | `GcLookRows` | Session rows | src/look_rows.rs#11 |
| function `LookRows::work` | `gc_look_rows_work` | Session rows | src/look_rows.rs#27 |
| function `LookRows::set` | `gc_look_rows_set` | Session rows | src/look_rows.rs#32 |
| function `Sim::lend_look_rows` | `gc_sim_lend_look_rows` | Session rows | src/look_rows.rs#76 |
| struct `LookPart` | `GcLookPart` | Session rows | src/look_rows.rs#112 |
| function `LookPart::decode` | `gc_look_part_decode` and `gc_content_part_unpack` | Session rows | src/look_rows.rs#169 |
| function `LookPart::digest` | `gc_content_part_pack` and `gc_look_part_digest` | Session rows | src/look_rows.rs#173 |
| function `LookPart::read` | `gc_look_part_read`, `gc_content_part_next` and `gc_content_decode_style` | Session rows | src/look_rows.rs#181 |
| `authoring::LookKind` | `game look descriptor` | Game data | src/authoring.rs |
| `authoring::Row` | `specialized row codec` | Game data | src/authoring.rs |
| `authoring::TableKind` | `game table descriptor` | Game data | src/authoring.rs |
| `authoring::TableRow` | `specialized table row codec` | Game data | src/authoring.rs |

## Size accounting

The seventeen files in join total 2,536 lines of production K. The separate
native owner adds 122 lines. The oracle harness is 5,144 lines across its top-level Rust, Python, shell, JavaScript
and K test files. The adapter is another 2,010 lines including its overlay
and test script. These counts exclude vectors, logs, the group check
driver and generated bindings. Neither harness nor adapter is ported code.
