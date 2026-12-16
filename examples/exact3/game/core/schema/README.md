# Game core schema

The tables describe the intended interface and state owners. Both source files remain partial. See [coverage.csv](coverage.csv)
for implemented behavior and [the audit response](AUDIT-RESPONSE.md) for reproduction details. Each row below takes its public name from
the [core index](../README.md). The private resolution targets are gc_schema_new,
gc_schema_check_layouts, gc_schema_owner, gc_schema_kinds,
gc_schema_has_cue and gc_schema_name.

| State | Owner and publication |
|---|---|
| Registration and list descriptors | The builder owns declaration order, defaults, pause selection and hook ids. The game supplies static list and shape data. No callback address enters K. |
| Schema | K reserves table space, resolves and validates a candidate in isolation. History keeps the immutable result and releases it after its last checkpoint. A refusal discards the candidate. |
| Writers, engine keys and marks | The schema determines the list owner. Only a capability or core step gets its key. World owns the live store and its revision. Marks borrow it during a read. |
| Capabilities | Each world owns its instances. Registration order determines execution, name order determines saves. A derived capability discards its cache on load and restore. |
| Shapes, hooks and errors | Data and game specializations supply shape, decoder and rebuild dispatch. K owns lookup, refusal precedence and diagnostics by index. The caller owns text and error lifetimes. |

## Interface targets

| Rust item | K counterpart | Group | Source |
|---|---|---|---|
| module `engine` | `gc_engine_*` | schema | src/engine.rs#1 |
| struct `engine::EngineKey` · impl Clone, Copy, Debug, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcEngineEngineKey` | schema | src/engine.rs#143 |
| function `engine::marks` | `gc_engine_marks` | schema | src/engine.rs#177 |
| function `engine::resource_digest` | `gc_resource_hash_plan`, `gc_engine_resource_chunk`, `gc_engine_paged` | schema | src/engine.rs#182 |
| struct `engine::Marks` · impl Clone, Copy, TrivialClone | `GcEngineMarks` | schema | src/engine.rs#193 |
| function `engine::Marks::revision` | `gc_engine_marks_revision` | schema | src/engine.rs#239 |
| function `engine::Marks::entity` | `gc_engine_marks_entity` | schema | src/engine.rs#244 |
| function `engine::Marks::changed` | `gc_engine_marks_changed` | schema | src/engine.rs#250 |
| function `engine::Marks::marked` | `gc_engine_marks_marked` | schema | src/engine.rs#257 |
| function `engine::Marks::marked_links` | `gc_engine_marks_marked_links` | schema | src/engine.rs#262 |
| function `engine::Marks::marked_entities` | `gc_engine_marks_marked_entities` | schema | src/engine.rs#267 |
| function `engine::Marks::changed_pages` | `gc_engine_marks_changed_pages` | schema | src/engine.rs#277 |
| function `engine::Marks::changed_subtrees` | `gc_engine_marks_changed_subtrees` | schema | src/engine.rs#289 |
| function `engine::Marks::pages` | `gc_engine_marks_pages` | schema | src/engine.rs#296 |
| function `engine::insert` | `gc_engine_insert` | schema | src/engine.rs#330 |
| function `engine::remove` | `gc_engine_remove` | schema | src/engine.rs#337 |
| function `engine::get_mut` | `gc_engine_get_mut` | schema | src/engine.rs#344 |
| trait `engine::DerivedCapability` | `GcEngineDerivedCapability (specialize)` | schema | src/engine.rs#350 |
| assoc const `engine::DerivedCapability::NAME` | `gc_engine_derived_capability_NAME` | schema | src/engine.rs#351 |
| function `engine::DerivedCapability::invalidate` | `gc_engine_derived_capability_invalidate` | schema | src/engine.rs#353 |
| trait `Saved` | `GcSaved (specialize)` | schema | src/registry.rs#21 |
| trait `Derived` | `GcDerived (specialize)` | schema | src/registry.rs#25 |
| trait `Look` | `GcLook (specialize)` | schema | src/registry.rs#34 |
| function `Look::until` | `gc_look_until` | schema | src/registry.rs#38 |
| trait `Writable` | `GcWritable (specialize)` | schema | src/registry.rs#221 |
| trait `Sealed` | `GcSealed (specialize)` | schema | src/registry.rs#225 |
| trait `WrittenBy` | `GcWrittenBy (specialize)` | schema | src/registry.rs#231 |
| assoc type `WrittenBy::Writer` | `gc_written_by_Writer` | schema | src/registry.rs#232 |
| enum `By` &nbsp; Game, Engine · impl Clone, Copy, Debug, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcBy` | schema | src/registry.rs#237 |
| enum `ByGame` &nbsp;  | `GcByGame` | schema | src/registry.rs#246 |
| enum `ByEngine` &nbsp;  | `GcByEngine` | schema | src/registry.rs#250 |
| trait `GameBundle` | `gc_game_bundle` | schema | src/registry.rs#256 |
| trait `GameQuery` | `gc_game_query` | schema | src/registry.rs#263 |
| trait `Resource` | `GcResource (specialize)` | schema | src/registry.rs#298 |
| enum `ContentFault` &nbsp; BytesInSave, SkipDigest, Rehash, RebuildOnOpen, CurrentArgsOnLoad, SkipRestore, DecodeOnAdmit, ResolveOnRestore, AdmitComputed, TrustResolver, BuildBeforeResolve, UnlimitedSource · impl Clone, Copy, Debug, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcContentFault` | schema | src/registry.rs#304 |
| trait `Rebuild` | `GcRebuild (specialize)` | schema | src/registry.rs#328 |
| assoc const `Rebuild::READS` | `gc_rebuild_READS` | schema | src/registry.rs#330 |
| function `Rebuild::rebuild` | `gc_rebuild_rebuild` | schema | src/registry.rs#333 |
| struct `Cleared` | `GcCleared` | schema | src/registry.rs#361 |
| struct `ColumnEntry` (id, name, short, writer, about, class, kind, reads, rebuild) | GcColumnSpec, GcColumnKind and gc_schema_columns | schema and typed Store | src/registry.rs#370 |
| struct `LookEntry` (id, name) | `GcLookEntry` | schema | src/registry.rs#391 |
| struct `ResourceEntry` (id, name, short, about, shape, decode) | GcResourceEntry, gc_schema_info and gc_schema_open_resource | schema and resource owner | src/registry.rs#397 |
| function `ResourceEntry::of` | `gc_resource_entry_of` | schema | src/registry.rs#411 |
| struct `List` (id, name, path, columns, looks, resources, cues, deadlines) | `GcList` | schema | src/registry.rs#432 |
| enum `Cost` &nbsp; Pages, Bytes (0) · impl Clone, Copy, Debug, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcCost` | schema | src/registry.rs#451 |
| trait `Capability` | `GcCapability, GcFactoryKey, GcFactoryLoan` | schema | src/registry.rs#460 |
| function `Capability::name` | `gc_factory_name` | schema | src/registry.rs#462 |
| function `Capability::checkpoint` | `gc_capability_checkpoint` | schema | src/registry.rs#464 |
| function `Capability::restore` | `gc_capability_restore` | schema | src/registry.rs#466 |
| function `Capability::save` | `gc_capability_save` | schema | src/registry.rs#468 |
| function `Capability::load` | `gc_capability_load` | schema | src/registry.rs#470 |
| function `Capability::checkpoint_cost` | `gc_capability_cost` | schema | src/registry.rs#472 |
| function `Capability::as_any` | `gc_capability_as_any` | schema | src/registry.rs#473 |
| function `Capability::as_any_mut` | `gc_capability_as_any_mut` | schema | src/registry.rs#474 |
| struct `Registration` · impl Clone, Default | `GcRegistration` | schema | src/registry.rs#483 |
| type alias `Boundary` | `GcBoundary` | schema | src/registry.rs#519 |
| function `Registration::new` | `gc_registration_new` | schema | src/registry.rs#530 |
| function `Registration::seed_one_map_identity` | `gc_registration_seed_one_map_identity` | schema | src/registry.rs#561 |
| function `Registration::list` | `gc_registration_list` | schema | src/registry.rs#567 |
| function `Registration::tick_rate` | `gc_registration_tick_rate` | schema | src/registry.rs#577 |
| function `Registration::supplied_ids` | `gc_registration_supplied_ids` | schema | src/registry.rs#582 |
| function `Registration::hz` | `gc_registration_hz` | schema | src/registry.rs#590 |
| function `Registration::page_rows` | `gc_registration_page_rows` | schema | src/registry.rs#596 |
| function `Registration::capability` | `gc_registration_capability` | schema | src/registry.rs#606 |
| function `Registration::capability_with_boundary` | `gc_registration_capability_with_boundary` | schema | src/registry.rs#620 |
| function `Registration::pause` | `gc_registration_pause` | schema | src/registry.rs#633 |
| function `Registration::lists` | `gc_registration_lists` | schema | src/registry.rs#639 |
| function `Registration::saved_column` | `gc_registration_saved_column` | schema | src/registry.rs#644 |
| function `Registration::read_rows` | `gc_registration_plan_rows` and the registered Rust codec | schema | src/registry.rs#656 |
| enum `SimError` &nbsp; InitialContent (0), DuplicateId (name, other), DuplicateList (name), DerivedReadsNothing (name), DerivedReadsUnknown (name, id), Shape (what), Pause (field, why), DuplicateCapability (name, first, second), Content (id, why) · impl Clone, Debug, Display, Eq, Error, PartialEq, StructuralPartialEq | `GcSimError` | schema | src/registry.rs#700 |

## Runtime ownership

The standalone join uses the lead's `base/join`, `base/data.join`,
the diagnostic functions from `oracle/base/wire_provider.py`, and the
internal projections of payload, registration, rebuild and argwire from
`shared/`. Append this directory's `join` in order.
The full core join includes the rest of delivery and the other groups.

* `registry.lsrk` decides defaults, rate and page admission, list
  uniqueness, the first tracked list, column and resource ordinals,
  duplicate name order, derived read validity, maker requests, saved
  orders and content membership. It also checks ordinary paged
  declarations in standalone use. The runtime adapter calls the
  registered pages validator so that a replacement validator can run.
  K resolves core and capability ownership, cue membership, saved
  column and name lookups. The adapter uses K to set registration
  options, assign list, maker and boundary slots, select supplied IDs
  in declaration order and locate each list's kind range. A standalone projection exposes spans,
  argument and event handles, tick rate and chance id for descriptions.
* `closed.lsrk` binds Scene, Field, Ordinary and Example from their
  compiled definitions. K matches list IDs and all member counts before
  returning the core-first order, tick rate, page size and encoded
  argument shape. [The closed adapter](oracle/adapter/games.rs) compares
  these registrations to the original four games. Open games still call
  Rust to construct a Registration and typed Args shape.
* The same file runs the registered rebuild bodies. The scratch Sim
  dispatches membership, pose and matrix columns through K inside the
  existing change guard. Rust Tree supplies immutable links and walked
  frames. K selects the resulting entity and frame pairs. Rust publishes
  the typed values in Store. Empty and cache bodies have direct tests.
  Game-defined World effects and scratch operations remain in Rust.
* `scalar.lsrk` decodes and encodes unit, bool, u32, u64, f32 and f64
  in the scratch Sim. The adapter maps registered Rust types to tags,
  converts between values and words, and maps errors to DecodeError.
  K checks exact consumption, produces the full refusal text and
  canonicalizes the encoded bytes. The unmodified data tests also
  exercise these codecs through the alternate entry. It accepts the
  static types used by those tests. A second run retains the original
  structural checks for every input, including scalars.
* `resource.lsrk` resolves a resource ordinal to its list, entry and
  stable declared ID. The integrated adapter binds the corresponding
  static Rust callbacks. A separate closed byte reader stages an owned
  value in the lead's payload pool. It checks claims, generation, kind
  and exact size before copying. The pool lives for one call in this
  probe. A caller in K can use `gc_schema_resource_read` on its own
  retained arenas. Open typed readers and the live World keep their
  Rust objects, including custom clone, encoding and drop operations.
* `layouts.lsrk` walks canonical shape bytes in preorder. It compares
  repeated named subtrees and computes identities for the two shared
  paged shapes. `diagnostics.lsrk` renders all SimError variants
  except InitialContent, whose fragment belongs to the content owner.
* `rows.lsrk` separates registered runs from structural decoding.
  For `Registration::read_rows`, K locates the saved column, checks
  zero rows, row count and the 64× and 16 MiB allocation limits, and
  writes a 12-byte dense run header. The store uses it for the
  allocator and column. Rust owns the pages and physical layout,
  rechecks the budget and dispatches the registered decoder and
  encoder. The caller's Writer receives bytes only after an exact
  read succeeds. A custom type can refuse or rewrite a structurally
  valid value, including by validating PagedMap key order.
  A second check observes the K decision before the store can hide
  an undercharge. Its negative control passes the store the original
  layout after giving the K planner a zero page payload.
* `gc_registration_read_rows` is the structural reader. It is tested
  independently against standard wire types and used by the alternate
  data entry and Camp comparisons. Parent links and pending counts
  support declared types beyond depth 64. Shape and capacity metadata
  alone cannot specify a game's custom codec.
* `engine.lsrk` admits writes, filters changed entities, selects live
  activity samples, builds half-open page ranges, formats refusal text
  and decides derived cache invalidation and cost.
  The integrated scratch Resources store calls K on a cold ordinary
  digest. Typed encoding supplies the presence byte. The first call
  writes the full u64 length once into the hash, and later calls
  continue with raw bytes. Six u64 words retain the stream across
  64 KiB windows. A single window takes the same path as the original
  byte digest test. The World hash plan selects sealed or cached
  answers before requesting any resource loan. Rust still owns
  the memo cell, typed callback dispatch, transport of mark data,
  publication, tree changes, entity resolution, typed writes, loans,
  component names for panic messages and capability instances.
* `makers.lsrk` keeps separate live and candidate capability arenas.
  Six closed factories, loads, saves, Probe and Dropper use the lead's
  bodies. The adapter compares against the original implementations in
  the test games. A failed section discards all candidate writes.
  Factory keys separate registrations even when the Rust type is
  identical. Candidate gates and live gates have different world
  identifiers. A saved name validates a selected body. Registration
  order decides type lookup and name order decides persistence.
* `declared.lsrk` validates the Kind passed to the live run planner.
  The alternate data entry also uses the declared graph reader and
  writer to stage canonical spans on private 64-row pages. Only a
  successful install returns a length. The shared row reader owns
  events and text for a single bounded row with matching registered
  id. The streaming run path remains necessary for concatenated rows.
  The Identity specialization registers and stages the Core derive
  graph. Other game types still require the static declaration and
  typed construction from the host.
* `windows.lsrk` probes the two mark windows, applies floors and
  merges changed bits with presence on both sides. The live adapter
  uses the result for marked, changed, changed_pages and activity.
  Each sealed mark cache lives for one borrowed word. K returns
  order and presence to the iterator. The byte fetch entry installs
  the detached Sample bundle and opens a shared game query over an
  initialized dense range. Typed mutable references remain with Store.
* `paged.lsrk` uses the caller's slot id, body, known flag and memo.
  The four bindings are Map, Values, Value and ResourceNested. Map
  borrows a Pages pool and matching roots. Writes invalidate the
  memo before dispatch. Invalid bindings leave the memo unchanged.
  The closed tests compare both cache modes to typed Rust callbacks.
* `captured.lsrk` holds the Shapes resource set through a live
  replacement and restore. Its two byte destinations receive the
  restored and displaced claims before release. A valid result
  includes the restored revision and any retained content digest.
  The combined size must fit the shared payload pool.
* `retained.lsrk` pins an old page and installs its replacement.
  It compares graph events from both versions and names the first
  differing path. Inputs are canonical spans in a borrowed pool.
  The separate About entry follows hints and field capacities.
  [The projection checks](oracle/adapter/retained.rs) include actual
  checkpoint, paged and save comparisons. This path-only interface
  cannot distinguish equal rows from reader failures.
* `builder.lsrk` owns standalone list, maker and boundary slot allocation,
  pause and fault selection, game term admission and the generation and
  reference count of a sealed schema. These are private K state tests.
  Rust still builds the original Vecs, owns the live reference counts
  and chooses typed constructors, decoders, hooks and specializations.
  The authoring metadata projection also runs only in differential tests.

The Camp fixture under `oracle/` uses four separate state slots for
the active simulation, retained checkpoint, fork and loaded copy.
The shared setup table is immutable. K replays the append log to
reconstruct each owned vector and the resource. This specialization
has eight tick slots. Rust still provides the live Sim, world hashes,
allocator and actual serialization of the complete game. The alternate
data entry calls K for byte consumption, canonicalization and structural
errors and uses the type's decoder for aggregate hydration. It runs only in the
two named upstream test files. The suite still marks the outside-read warning ignored.
The check runs it separately. The K recorder controls whether a
new site is retained. The scratch driver carries that location to
the warning and checks the authored file and line.

### Storage contract

The closed game catalog uses four u64 words per compiled list, in
order ID, columns, looks and resources. Supply the original package and
module name bytes. Count zero refuses a bind. On success `first` and
`second` identify catalog indices. Read only the published prefix.
An argument shape takes at most 18 bytes for these four games.

Rebuild source triples contain a packed entity, flags and a frame
index. Flags 1, 2, 4 and 8 denote Transform, a parent, a computed
pose and a matrix. Each output pair carries an entity and value.
The return is the active count, u32::MAX on refusal or u32::MAX−1
for a saved column with no callback. A derived count of zero clears
the destination. Keep the frame loan valid through publication.

Scalar tags 0 through 5 follow the order above. A successful decode
returns the word and no text. On code 1 or 2 read `written` diagnostic
bytes and the offset. Code 8 means invalid transport. A 64-byte
reason buffer suffices. Encoding needs at most eight bytes and
returns u32::MAX on invalid bits, tag or insufficient space.

Each descriptor takes four u64 words, in order tag, id, UTF-8 start and
length. Names live in a separate byte loan. List tags 0 and 7 open a list,
where 7 supplies deadlines. Tags 1 through 6 identify saved, derived,
resource, look, derived read and cue. Append reads immediately after
their derived declaration. Tags 8 and 9 declare capabilities without
and with a list. Tags 10 through 12 carry content, paged and supplied
content ids. Use a separate candidate table of eight u32 words per
descriptor. Its columns store list, component and resource rows, saved
order, resource order, maker order, content order and per-row ordinal.
The last column of a list holds its resource base.

A successful `gc_schema_new` publishes counts. A maker request returns
11 with its zero-based index. Append the answer and retry with the full
input. Only the next requested maker runs. Refusals 1 through 10 carry
policy, duplicate, read, content or paged errors. Codes 12 and 13 reject
invalid transport or an undersized table. A short table reports required
and available row counts. Reuse scratch after a refusal. Retain all
immutable loans together until final release. No slice escapes a K call.

The [private dependency manifest](oracle/vendor/README.md) pairs the
replay with Delivery's reader layout. It uses no live sources from
Game Data or Content. The runner verifies the fixture hashes and
selects the newest published Base snapshot by number. The check
compares the three core Base files byte for byte with that snapshot
and reports all byte matches between the private inputs and Base.

## Reproduction

Run in this directory with the environment from PORTING.md, including
`LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR` and `CARGO_TARGET_DIR`.
For checks and timing set `RUST_TREE` to the pinned Exact3 checkout.
Cargo uses its game workspace toolchain offline with the lockfile.
Explicit `K_PIN` and `EXACT3_PIN` take precedence over the pin files
under `KPORT`. The check records the compiler and checker hashes and
refuses to publish if either changes. On Darwin, a failed lld probe
triggers a retry with the SDK's ld in the scratch directory.
The upstream discovery test needs the Bun version in package.json.
The runner also checks for that version in the user's versioned Bun directory.

* `./check.sh build` verifies and builds native64 and wasm32 without Rust.
* `./check.sh` also harvests Rust answers, requires an exact vector match,
  runs three-arm tests and standalone Wasm, overlays a scratch copy of
  registry, engine, recorder, resource, presentation, warning,
  simulation and hierarchy call sites, runs
  core and Drift tests, checks individual
  K mutations, compares Camp row runs on the native ABI, replays the
  [Camp trace](oracle/trace.txt) and links the unmodified data and
  derive_names tests to the alternate row entry. The final gate writes
  [evidence.json](evidence.json). The run checks stock and integrated
  depth and allocation limits, observes successful ABI calls, requires
  rejection of skipped calls and discarded answers, and runs 29
  seeded million-case comparisons plus 140,013 standalone decodes
  per type for ten types. The digest case has no refusal branch.
  The supplied-ID selector includes an exact starting-index hit.
  Each of the six argument families checks decode and encode.
  Other comparisons include the public registration
  entry on custom and PagedMap rows, a roster comparison by ordinal
  and a comparison with downcasts of byte-backed AnyResource values.
  The capability session comparison permutes bounded sections. The
  retained comparison uses generated pairs of vectors of enums with
  array, option and bounded text fields. Equal and invalid inputs
  both expect no path. The registered checks add closed resource
  readers, dependency updates, packed save directory queries and
  the Core Identity derive and bounded row paths. For both Identity
  paths the harness skips the call and alters the first output byte
  in separate runs. Each fault must fail on the first input.
  Twelve entries build through actual K sibling
  imports on both targets. Their tests run again in the join. The
  separate Gauge projection imports records and shapes, decodes the
  old wire header, declares the current defaults and checks mapping,
  conversion and both refusal cases on native and Wasm.
  [The observation program](oracle/effects.rs) checks which caller
  outputs change after each K binding returns an altered result.
  A second scratch build installs the [Rust fallbacks](oracle/adapter/fallback.py).
  One process per binding calls K, corrupts its answer and returns
  the original Rust result. The ordinary output now agrees with Rust
  while the required change disappears. The check must catch this
  for every entry. The closed game bindings and alternate data entry use
  separate skip, change and discard controls. The authored warning
  checks skipped and changed calls. The registered resource comparison
  also changes metadata and the returned cursor independently.
  The check removes the private observation helpers before running the
  full suites so the original public API inventory still applies.
  The scratch store exposes the real Kind layout and constructor
  flags, mark windows and a cursor for transporting returned masks.
  The overlay checks the original test files byte for byte. The differential harvest
  instruments separate copies. All logs stay in the printed build directory.
* `python3 oracle/check_mutations.py` reproduces the separate kmutate
  sample of 40 faults for each file except the historical exhaustive
  sweeps of 62 candidate changes in `resource.lsrk`
  and 26 in `scalar.lsrk`, plus all 38 in `observations.lsrk` and 35
  in `paged.lsrk`. It runs the transitively
  affected tests from the committed vectors and private checks. Review
  the equivalent cases in [mutation-survivors.tsv](mutation-survivors.tsv).
  [Sample provenance](mutation-inputs.tsv) identifies the matching
  evidence revisions. The input hash is SHA-256 of the first six
  fields in order, each followed by LF. The Exact3 Git tree includes
  the implementation, tests, scripts, private inputs and shared sources.
  These are historical observations. The command always runs the
  requested sample, with no reuse of prior verdicts.
* `../check.sh build` verifies the combined group join.
* `./check.sh bench` measures alternating runs of registered name lookups
  for Drift. See [the paired samples](oracle/bench.csv).

The data oracle compares NaNs by class through the canonical NaN
encoding of Data. All other floating values are compared bit for bit,
including both signs of zero.

### Scaffolding

Physical line counts exclude generated artifacts and data vectors.
The production group has 1,862 K lines. The oracle has 3,418 Rust lines
(including the benchmark), 1,516 Python lines, 1,621 K lines of private
checks and 16 JavaScript lines. The adapter adds 1,568 Rust lines and
931 Python lines. The shell entry has 16 lines. The twelve direct imports
use 51 header lines. The private dependency snapshot adds 1,141 K
lines and 124 Rust lines. Shared source files in the adapter count once.
No scaffolding earns source coverage.

## Registered column and resource bodies

For each list, gc_schema_columns takes six u64s per declaration in
order (id, stride, alignment, derived, clone, drops). It returns the
number of five-word rows (id, alignment, offset, size, shape handle)
or u32::MAX. A saved handle indexes the list of shape factories and
a derived column has u32::MAX. The host checks compatibility before
installing any layout for unsafe typed operations.

For Table, Blob and Seen use body 1, 2 and 3 respectively with the
original registered id. gc_schema_info emits the declared wire and
the concatenated declared, short and field names, with lengths and
tool form in its result. Zero width refuses the request.
gc_schema_open_resource requires exactly that wire. It returns the
reader result and leaves any suffix unconsumed. A successful loan
copies the raw representation for hydration or canonical bytes for
encoding. The temporary resource claim ends before return.

## Read dependencies

gc_schema_record borrows one bank at a time. The inline owner mask
travels as first, the following words as spill, and every explicit
observation as a triple in declaration order. The returned count
controls publication. A non-MAX deadline indexes the Before entry
and arms the wake hook. Step status 1 asks for a larger spill. The
scratch adapter retains the first outside resource location alongside
its dependency until the next successful presentation replaces it.

## Exact save sections

gc_schema_section parses into a private directory and checks the
selected namespace, id, declared wire and any sealed digest. A packed
result borrows the capture at start. A compact result owns the first
length bytes of its separate destination. Storage 1 selects an
externally supplied claim. Preserve both the capture and expanded
loans until every reader finishes. On parser failure the result
preserves the provider's code, version, byte position (at), reason
(why) and detail. The loan is empty. The generated differential
checks the corresponding Rust variant, fields and displayed error.
Codes 20 through 23 report an absent id, a mismatched declaration,
a different content digest and an unsuccessful section loan.
