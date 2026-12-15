# exact-game-asset

Experimental K library for the game workspace. Source order is in `modules`.
Run `./check.sh` inside a sourced lane. `./check.sh bench` compares chain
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
| lib, Picture, Sound, Model, Texture, named, Asset::KIND, Kind, RollKey::words, assets!, ASSETS | named, kind tags 1–6, words, declare | game owns immutable paths and declarations, K validates UTF-8 and hashes |
| Rectangle {picture,key}, named, frame, key, NAMED, PICTURE_BYTES | rectangle, frame, key, high bit and 1 GiB | caller owns values |
| Data for handles, Rectangle, Fact, Facts, components!, list, register | data, decode, schema, shape, skip, about, register | world installs resolved rows, core owns registration |
| Fact {handle,asked,frames,width,height,ticks}, Facts::new, rows, frames, size, ticks, resolve, FACT_NAMES | facts_sort, probe, fact, resolve, bits 1/2/4 | facts table owns sorted rows, lookup borrows, reject duplicate or unasked data before install |
| record::MAGIC, VERSION, PICTURE_HEADER, SOUND_HEADER, RECT, Sampling, Rect, Cut, Refused::code, fix, ReadSeed | EXAR v2, strides 28/16/32, raw tags, rect words, code and fix for 820–839, seed tags | immutable constants, test seeds belong to each reader |
| picture, picture_seeded, PictureRecord {width,height,sampling,border}, frames, rect, named, pixel_bytes, row_into, pixels_into | picture, picture_rect, pixel_bytes, pixels | reader validates before publication, caller grants sized output rows |
| palette, write_picture | palette, write_picture | K chooses first-use palette or row differences and size, writer publishes validated prefix |
| sound, sound_seeded, SoundRecord {rate,channels,packed}, len, is_empty, frames, samples_into, write_sound, write_packed_sound | sound, pcm, write_sound | K owns independent channel histories, client owns sample storage |
| catalogue::MAGIC, VERSION, HEADER, ROW, VARIANT_MAGIC, VARIANT_HEADER, VARIANT_ROW, Place, Cells, Entry, Variant | EXAC v2 28/64, EXCV1 12/24, entry words and variant words | fixed rows in catalogue bytes |
| Catalogue {layer,pools}, read, read_seeded, len, is_empty, entry, find, find_counted, rect, frame, named | catalogue, entry, search, rect | K checks order and ranges and charges comparisons, catalogue lends rows |
| write, write_with_variants, digests, select_encoding | write_catalogue, variants in projection or digest mode | writer owns fresh buffer, K intersects six pool masks before projection |
| model_picture::CLASSES, Encoding::PRIORITY, from_byte, bit, block_size, bytes_per_block, level_bytes, chain_bytes | class, priority, encoding, bit, block, unit, level_bytes, chain_bytes | immutable tags and byte counts |
| EncodingSet::EMPTY, RGBA8, ASTC_4X4, ASTC_8X8, BC7, ALL, of, with, union, contains, bits | mask 0/1/2/4/8/15, bit, union, contains | caller owns mask |
| Mips {size,srgb,encoding}, read, levels, level, write, write_encoded | mips, level, write_mips | validated level windows borrow original payload |
| model::HEADER, VERTEX, PART, MATERIAL, NODE, NONE, MAX_BYTES, Part, Material, Node, ModelRecord::read, counts, vertices, indices, part, material, node, picture, write | strides 40/36/48/96/80, max u32, 128 MiB, model, section, count, row_words, write_model | six checked ranges, output owns bytes, defaults applied at boundary |
| animation::RigNode, Joint, Binding, Weights, CurveKey, Curve::len, is_empty, key, AnimationClip {name,id,length}, curve, node_count, clip_id | row_words, count, curve, section, hash | clip and key ranges borrow model |
| AnimatedModel {geometry}, read, node_count, joint_count, clip_count, node, rest_pose, parent, joint, binding, weights, clip | animation, count, row_words, section | geometry plus eight sections checked together |
| Animation, Motion, animation::write | write_animation | writer owns names and descriptors, K validates before returning |
| OwnedAnimatedModel::read, view, bytes | animation, view | retain one original allocation with 14 offsets, lend without revalidation |
| skeleton::Matrix::IDENTITY, of, point, times, compose | matrix, point, times, compose | caller grants worlds and palette, K checks finiteness in write order |
| ASSET_BUNDLE_MAGIC, AssetFamily, FamilyMetrics, AssetBundle {families,records}, encode, decode, select, records_for, family_metrics | EXASBND1, encode_bundle, bundle, select, records_for, metrics | K controls digest order, deduplication, admission and counts, bundle owns copied bytes |
| START, KEPT, Shelf::ready, arrays, entry, entries, keep, kept, owners, seeded, seed, find, placed, Owned, Found, Placed | shared shelf bytes, keep, owners, entry, search, find | shelf retains catalogue and eight registrations, arrival alone publishes readiness |
| Arrival::begin, models, seed, bound, wanted, missing, record, animated_record, take_record, is_complete, step, rows, visits, Target, Write, Missed | begin, bound, waiting, admit, take, complete, request, step, ack, cancel | K controls pending slots, validation, seal and credit. Host holds loans to original allocations, executes write requests and releases on cancellation or transfer |
| asset_refusals_wasm::verdicts, model_verdicts, motion_counts | verdicts, model_verdicts, motion_counts with embedded fixture exports | test driver owns fixture bytes |

## Build and evidence

From the lane root run the following commands. The checkout and pinned Rust
source must be siblings. The first output line names a fresh scratch directory.

```sh
source /home/ccheever/k-port/lanes/game-asset/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/game/asset"
./check.sh
./check.sh bench
```

The main check writes [evidence.json](evidence.json) only after all gates
succeed. [coverage.csv](coverage.csv) uses the brief's line counts and the
highest demonstrated rung per file. A partial file can have integration
evidence. The Rust tests remain the executable input source for the complete
native run. The separate cross-build corpus is smaller. See
[research.md](research.md) for the distinction and the open limits.

* `oracle/join.py` follows `modules`, with exact function selections for
  base text, core chance and math. It checks references to joined functions.
  All dependency files in `vendor/` are unchanged copies.
* `oracle/harvest.py`, `fixtures.rs`, `state.rs` and `vectors.rs` link
  the original library. The generated `vectors` file pairs a group with
  hexadecimal bytes. The group defines the little-endian fields and lengths.
  `oracle/replay.py` packs length-prefixed pages for `laser test` and Node.
  Large cases run in separate pages. The three example exports contain only
  fixture inputs and return the K computations for direct comparison.
* `oracle/mutate.py` runs each substitution in isolation on the corresponding
  tests and their transitive function dependencies. Only an ordinary false
  result in all three arms counts as a kill.
* `oracle/adapter/run.sh` makes a scratch copy, checks the asset test tree and
  clips tree against the pin and replaces asset implementations. The owner
  unit tests and sound doctest come from the pin. The separate native FFI
  crate links the generated library. Its only handwritten unsafe operations
  lend little-endian PCM, repr(C) poses and transparent matrices. The
  asset crate still forbids unsafe code. `integrated.py` compares test names
  and outcomes, ignoring doctest line numbers and scheduling order.

## Storage contract

Portable clients give K non-overlapping working slices with these capacities.
Use the checked constructors before accessors. An ABI binding verifies a loan's
representation. It cannot prove that metadata belongs to a particular buffer.

| Loan | Units and interpretation |
|---|---|
| picture, sound, catalogue, mip metadata | 12, 5, 7, 4 u32 words respectively |
| catalogue entry, rectangle | 17 u64 words in wire order, eight u32 words with signed pivots held as bits |
| model, animated model, owner view | 7 or 15 u32 boundaries, then 14 pairs of offsets |
| pose, matrix, curve key | 10 or 12 f32 components, 14 u32 words for the key |
| facts | six u64 cells per row in declaration order. A four-word probe requests individual rows from a padded host slice |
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

Rust still supplies const evaluation, static strings, the typed Data and
component registration interface and macro expansion in the overlay.
Encoding and EncodingSet methods there forward at runtime and lose their
Rust const qualifier. K's hand-expanded records are tested separately.
The adapter is a test fixture and cannot replace the shipping crate.

## Line accounting

The library contains 2,036 lines of K plus 74 lines for the example.
Scaffolding excluded from the port consists of 719 Rust, 415 K, 218 Python
and 24 JavaScript lines in the top level of `oracle/`, 1,401 Rust, 26 Python
and 27 shell lines under `oracle/adapter/`, and the 48-line check script.
These are physical lines. Generated sources, dependency copies, test logs and
the saved timing samples are excluded.
