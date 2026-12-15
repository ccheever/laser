# exact-game-asset

Experimental K library for the game workspace. Source order is in `modules`.
Run `./check.sh` with the environment below. `./check.sh bench` compares chain
size calculations across the four encodings, alternating optimized builds,
checking the totals and reporting paired elapsed nanoseconds and memory.
Use the median paired difference for description only. The shipping Rust stays.

## Interface and ownership

This is the implemented runtime interface. See coverage.csv for implementation and evidence.
Names in the K column have prefix `ga_` for operations and `GA_` for constants.
Use u32 tags in declaration order unless a wire discriminant is explicit.
Keep byte counts in u64, indices in u32, float payloads in raw words. A
read borrows its bytes. Publish a view only after successful validation.
An unexpected trap discards the pending output and leaves its charge unknown.
Errors use numeric codes, with zero for success. Rust presents the original
enum, panic text, borrowed slices, constant declarations and trait signatures.

| Rust public surface (including reexports) | K operation or representation | Publication and lifetime |
|---|---|---|
| lib, Picture, Sound, Model, Texture, named, Asset::KIND, Kind, RollKey::words, assets!, ASSETS | named, kind tags 1–6, words, decl_kind, decl_text, declare | game owns immutable paths and declarations, K validates UTF-8 and hashes |
| Rectangle {picture,key}, named, frame, key, NAMED, PICTURE_BYTES | rectangle, frame, key, high bit and 1 GiB | caller owns values |
| Data for handles, Rectangle, Fact, Facts, components!, list, register | data_size, data, read_plan, decode, schema, shape, skip, field, about, list, registration, register | world installs resolved rows, core owns registration |
| Fact {handle,asked,frames,width,height,ticks}, Facts::new, rows, frames, size, ticks, resolve, FACT_NAMES | facts_sort, sorted, probe, fact, resolve, fact_error, bits 1/2/4 | facts table owns sorted rows, lookup borrows, reject duplicate or unasked data before install |
| record::MAGIC, VERSION, PICTURE_HEADER, SOUND_HEADER, RECT, Sampling, Rect, Cut, Refused::code, fix, ReadSeed | EXAR v2, strides 28/16/32, raw tags, rect words, code and fix for 820–839, seed tags | immutable constants, test seeds belong to each reader |
| picture, picture_seeded, PictureRecord {width,height,sampling,border}, frames, rect, named, pixel_bytes, row_into, pixels_into | picture, picture_rect, pixel_bytes, pixels | reader validates before publication, caller grants sized output rows |
| palette, write_picture | palette, write_picture | K chooses first-use palette or row differences and size, writer publishes validated prefix |
| sound, sound_seeded, SoundRecord {rate,channels,packed}, len, is_empty, frames, samples_into, write_sound, write_packed_sound | sound, pcm, write_sound | K owns independent channel histories, client owns sample storage |
| catalogue::MAGIC, VERSION, HEADER, ROW, VARIANT_MAGIC, VARIANT_HEADER, VARIANT_ROW, Place, Cells, Entry, Variant | EXAC v2 28/64, EXCV1 12/24, entry words and variant words | fixed rows in catalogue bytes |
| Catalogue {layer,pools}, read, read_seeded, len, is_empty, entry, find, find_counted, rect, frame, named | catalogue, entry, search, rect | K checks order and ranges and charges comparisons, catalogue lends rows |
| write, write_with_variants, digests, select_encoding | write_catalogue, variants in projection or digest mode | writer owns fresh buffer, K intersects six pool masks before projection |
| model_picture::CLASSES, Encoding::PRIORITY, from_byte, bit, block_size, bytes_per_block, level_bytes, chain_bytes | class, priority, encoding, bit, block, unit, level_bytes, chain_bytes | immutable tags and byte counts |
| EncodingSet::EMPTY, RGBA8, ASTC_4X4, ASTC_8X8, BC7, ALL, of, with, union, contains, bits | mask 0/1/2/4/8/15, bit, union, contains, bits | caller owns mask |
| Mips {size,srgb,encoding}, read, levels, level, write, write_encoded | mips, levels, level, write_mips | validated level windows borrow original payload |
| model::HEADER, VERTEX, PART, MATERIAL, NODE, NONE, MAX_BYTES, Part, Material, Node, ModelRecord::read, counts, vertices, indices, part, material, node, picture, write | strides 40/36/48/96/80, max u32, 128 MiB, model, section, count, row_words, write_model | six checked ranges, output owns bytes, defaults applied at boundary |
| animation::RigNode, Joint, Binding, Weights, CurveKey, Curve::len, is_empty, key, AnimationClip {name,id,length}, curve, node_count, clip_id | row_words, count, curve, section, hash | clip and key ranges borrow model |
| AnimatedModel {geometry}, read, node_count, joint_count, clip_count, node, rest_pose, parent, joint, binding, weights, clip | animation, count, row_words, section | geometry plus eight sections checked together |
| Animation, Motion, animation::write | write_animation | writer owns names and descriptors, K validates before returning |
| OwnedAnimatedModel::read, view, bytes | owner_open, owner_bytes, owner_loans, owner_release, view | retain one original allocation with 14 offsets, lend without revalidation |
| skeleton::Matrix::IDENTITY, of, point, times, compose | matrix, point, times, compose | caller grants worlds and palette, K checks finiteness in write order |
| ASSET_BUNDLE_MAGIC, AssetFamily, FamilyMetrics, AssetBundle {families,records}, encode, decode, select, records_for, family_metrics | EXASBND1, store, extract, encode_bundle, bundle, select, records_for, metrics | K controls digest order, deduplication, admission and counts, bundle owns copied bytes |
| START, KEPT, Shelf::ready, arrays, entry, entries, keep, kept, owners, seeded, seed, find, placed, Owned, Found, Placed | shared shelf bytes, ready, keep, keep_error, owners, owned, seeded, set_seed, entry, search, find | shelf retains catalogue and eight registrations, arrival alone publishes readiness |
| Arrival::begin, models, seed, bound, wanted, missing, record, animated_record, take_record, is_complete, step, rows, visits, Target, Write, Missed | begin, storage, bound, waiting, admit, transfer, take, complete, request, step, target, ack, cancel | K controls pending slots, validation, seal and credit. Host holds loans to original allocations, executes write requests and releases on cancellation or transfer |
| asset_refusals_wasm::verdicts, model_verdicts, motion_counts | verdicts, model_verdicts, motion_counts with embedded fixture exports | test driver owns fixture bytes |

## Build and evidence

Run from this directory. Set `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR`
and `CARGO_TARGET_DIR` to the pinned tools and writable build directories.
Use the pinned toolchain and put `kmutate` on PATH for the full run.
Set `RUST_TREE` to the root of the pinned Exact3 checkout for the full
and timing runs. The first output line names a fresh scratch directory.

```sh
./check.sh k
./check.sh
./check.sh bench
```

The first command builds the native K library and example exports without
consulting the Rust checkout. The fixture bytes are in `example_inputs.lsrk`.
The full run generates independent Rust answers and uses both targets.
`oracle/artifacts.py` gets the library paths from Cargo's JSON messages.
The matrix replay compares NaNs by class. It compares all other floating
point results by their bit patterns, including the sign of zero.
The main check writes `evidence.json` in its scratch directory after all
gates succeed. The [saved run](evidence.json) is a snapshot. Running the
check leaves tracked files unchanged. [coverage.csv](coverage.csv) uses
`wc -l` on the pinned Rust files and the
highest demonstrated rung per file. The Rust tests remain the executable input source for the complete
native run. The separate cross-build corpus is smaller. See
[research.md](research.md) for the distinction and the open limits.

* `oracle/join.py` follows `modules`, with exact function selections for
  base text, core chance, registration and math. `oracle/audit.py` checks
  both library and suite for unknown or duplicate declarations, nonliteral
  byte comparisons, float operand literals, wide signed slices and large
  local arrays.
  Every file in `vendor/` is a byte-for-byte copy taken at the last merge:
  `vendor/base/006/` of base snapshot 006 (`oracle/base.py` fails the
  check otherwise), and `vendor/game/{core,data,math}` and
  `vendor/gpu/device` of the lanes' files under `examples/exact3/`.
  `oracle/base.py` prints, for each of the latter, whether it still equals
  the tree's file; a lane's later change is reported, not fatal.
* `oracle/harvest.py`, `fixtures.rs`, `state.rs` and `vectors.rs` link
  the original library. `limits.rs` adds corruption and length cases.
  The full check compares the fresh reference output byte for byte with
  decompressed `oracle/vectors.gz`. The generated `vectors` file pairs a group with
  hexadecimal bytes. The group defines the little-endian fields and lengths.
  `oracle/replay.py` packs length-prefixed pages for `laser test` and Node.
  Large cases run in separate pages. The three example exports contain only
  fixture inputs and return the K computations for direct comparison.
* `oracle/mutate.py` runs each substitution in isolation on the corresponding
  tests and their transitive function dependencies. Only an ordinary false
  result in all three arms counts as a kill.
* The full check runs `oracle/campaign.sh` with seed 1 and a maximum
  of 40 changes per file. For a focused rerun use
  `bash oracle/campaign.sh record.lsrk catalogue.lsrk`. Each invocation
  of `oracle/fault.py` joins the copy and runs its committed packets.
  `oracle/results.py` regenerates `mutation-results.tsv` from the raw
  TSVs in scratch. Every survivor must match one
  [explanation](mutation-survivors.tsv) by file, line and edit. A stale
  explanation, timeout or failed baseline also fails the check. Evidence
  includes the table digest and counts. The [saved table](oracle/mutation-results.tsv)
  is a snapshot of the last full run.
* `oracle/adapter/run.sh` makes a scratch copy, checks the asset test tree and
  clips tree against the pin and replaces asset implementations. The owner
  unit tests and sound doctest come from the pin. The separate native FFI
  crate links the generated library. Its only handwritten unsafe operations
  lend little-endian PCM, repr(C) poses and transparent matrices. The
  asset crate still forbids unsafe code. `integrated.py` compares test names
  and outcomes, ignoring doctest line numbers and scheduling order.
  `oracle/hits.py` instruments the generated native functions and requires
  an entry for every asset body across tests, probes and example calls.
  Entry counts provide no branch or path guarantee.
* `oracle/adapter/probe.rs` runs on the stock and integrated crates. It
  compares saved values and shapes, field plans, reader positions after
  short reads, errors, constants, registration order and declarations.
  `example.rs` calls the K exports independently on the native host.

## Storage contract

Portable clients give K non-overlapping working slices with these capacities.
Use the checked constructors before accessors. An ABI binding verifies a loan's
representation. It cannot prove that metadata belongs to a particular buffer.

| Loan | Units and interpretation |
|---|---|
| picture, sound, catalogue, mip metadata | 12, 5, 7, 4 u32 words respectively |
| catalogue entry, rectangle | 17 u64 words in wire order, eight u32 words with signed pivots held as bits |
| model, animated model, owner view | 7 or 15 u32 boundaries, then 14 pairs of offsets. An owner retains a slot and length in two u32 words. Use GA_NONE for an empty slot |
| pose, matrix, curve key | 10 or 12 f32 components, 14 u32 words for the key |
| facts | six u64 cells per row in declaration order. A four-word probe requests individual rows from a padded host slice |
| registration | 12 u64 words for the core list, resource and supplied rows, 64 bytes of names and a phase and acknowledgement id |
| bundle | three u64 cells per descriptor holding encoding or digest, start and size. Four family slots suffice |
| shelf | 27 u64 words for readiness, seed, owner count and eight handle/size triples. Owner indices map to kept.0 through kept.7 |
| arrival | 16 u64 words, one order index, 13 slot words and one transfer index per catalogue entry, 18 request words, a staging loan and a preceding row |

On arrival, K sets capacity requests and chooses the indices to move, copy,
take or release. Only a successful admission exposes record bytes. After
each write the host acknowledges the request, then releases the indicated
slot. Cancellation returns live slot numbers. The host owns Rust allocation
and destruction, callback dispatch, reference counting, borrowed slice
lifetimes and presentation of Rust values. K reports refusal numbers.
Internal status 840 represents a panic from deliberately disabling a check
in a development test. It is outside the public refusal enum.

## Rust boundary

K owns allocation decisions and the retained indices. The native adapter
provides backing memory, projects records onto Rust types and invokes the
requested callbacks. An evolving save uses the dependency's `Cursor` with
the slot table described by K. Current schemas use K directly. The native
registry receives K's list, resource and supplied id in order. The
`assets!` adapter uses the pinned derive parser for Rust syntax and
links K into a procedural macro to emit declaration constants. Rust
resolves type aliases at constant evaluation.

The scratch build scopes `RUSTC_BOOTSTRAP=exact_game_asset` to the adapter
build for `const_eval_select` and `cfg(overflow_checks)` on the pinned
compiler. The 16 `pub const fn` definitions in lib.rs and model_picture.rs
retain their Rust constant bodies. The path-handle macro expands one
definition three times. The two const methods on `Refused` also keep
their constant bodies. Constant hashing uses Rust's `fnv1a`.
A Rust constant expression cannot call an external function. The constant
arm preserves those expressions, including const handle constructors and
mip sizes. The runtime arm calls K. No feature gate is used in the stock
oracle, no compiler file changes, and K builds independently. This test
facade depends on compiler internals and targets a little-endian native host.

## Line accounting

The library contains 2,521 lines of K plus 100 lines for the example and
its literal inputs. Scaffolding excluded from the port consists of 1,100
Rust, 1,231 K, 518 Python, 27 JavaScript, 20 shell and 13 C lines in the
top level of `oracle/`, 2,335 Rust, 85 Python and 44 shell lines under
`oracle/adapter/`, and the 70-line check script. These are physical lines. Generated sources,
dependency copies, test logs and the saved timing samples are excluded.
