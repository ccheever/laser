# exact-game-asset

Experimental K library for the game workspace. Source order is in `modules`.
Run `./check.sh` inside a sourced lane. `./check.sh bench` compares chain
size calculations across the four encodings, alternating optimized builds,
checking the totals and reporting paired elapsed nanoseconds and memory.
Use the median paired difference for description only. The shipping Rust stays.

## Interface and ownership

This is the target interface. See coverage.csv for implementation and evidence.
Names in the K column have prefix `ga_` for operations and `GA_` for constants.
Use u32 tags in declaration order unless a wire discriminant is explicit.
Keep byte counts in u64, indices in u32, float payloads in raw words. A
read borrows its bytes. Publish a view only after successful validation.
An unexpected trap discards the pending output and leaves its charge unknown.
Errors use numeric codes, with zero for success. Rust presents the original
enum, panic text, borrowed slices, constant declarations and trait signatures.

| Rust public surface (including reexports) | K operation or representation | Publication and lifetime |
|---|---|---|
| lib, Picture, Sound, Model, Texture, named, Asset::KIND, Kind, RollKey::words, assets!, ASSETS | named, kind tags 1–6, words, declaration rows | game owns immutable paths and declarations, K validates UTF-8 and hashes |
| Rectangle {picture,key}, named, frame, key, NAMED, PICTURE_BYTES | rectangle, frame, key, high bit and 1 GiB | caller owns values |
| Data for handles, Rectangle, Fact, Facts, components!, list, register | data, schema and registration descriptors | world installs resolved rows, core owns registration |
| Fact {handle,asked,frames,width,height,ticks}, Facts::new, rows, frames, size, ticks, resolve, FACT_NAMES | facts_sort, fact, resolve, bits 1/2/4 | facts table owns sorted rows, lookup borrows, reject duplicate or unasked data before install |
| record::MAGIC, VERSION, PICTURE_HEADER, SOUND_HEADER, RECT, Sampling, Rect, Cut, Refused::code, fix, ReadSeed | EXAR v2, strides 28/16/32, raw tags, rect words, codes 820–839, fix index, seed tags | immutable constants, test seeds belong to each reader |
| picture, picture_seeded, PictureRecord {width,height,sampling,border}, frames, rect, named, pixel_bytes, row_into, pixels_into | picture, rect, pixels, picture metadata | reader validates before publication, caller grants sized output rows |
| palette, write_picture | palette, write_picture | K chooses first-use palette or row differences and size, writer publishes validated prefix |
| sound, sound_seeded, SoundRecord {rate,channels,packed}, len, is_empty, frames, samples_into, write_sound, write_packed_sound | sound, pcm, write_sound | K owns independent channel histories, client owns sample storage |
| catalogue::MAGIC, VERSION, HEADER, ROW, VARIANT_MAGIC, VARIANT_HEADER, VARIANT_ROW, Place, Cells, Entry, Variant | EXAC v2 28/64, EXCV1 12/24, entry words and variant words | fixed rows in catalogue bytes |
| Catalogue {layer,pools}, read, read_seeded, len, is_empty, entry, find, find_counted, rect, frame, named | catalogue, entry, search, rect | K checks order and ranges and charges comparisons, catalogue lends rows |
| write, write_with_variants, digests, select_encoding | write_catalogue, variants, digests | writer owns fresh buffer, K intersects six pool masks before projection |
| model_picture::CLASSES, Encoding::PRIORITY, from_byte, bit, block_size, bytes_per_block, level_bytes, chain_bytes | class, priority, encoding, bit, block, unit, level_bytes, chain_bytes | immutable tags and byte counts |
| EncodingSet::EMPTY, RGBA8, ASTC_4X4, ASTC_8X8, BC7, ALL, of, with, union, contains, bits | mask 0/1/2/4/8/15, bit, union, contains | caller owns mask |
| Mips {size,srgb,encoding}, read, levels, level, write, write_encoded | mips, level, write_mips | validated level windows borrow original payload |
| model::HEADER, VERTEX, PART, MATERIAL, NODE, NONE, MAX_BYTES, Part, Material, Node, ModelRecord::read, counts, vertices, indices, part, material, node, picture, write | strides 40/36/48/96/80, max u32, 128 MiB, model, section, write_model | six checked ranges, output owns bytes, defaults applied at boundary |
| animation::RigNode, Joint, Binding, Weights, CurveKey, Curve::len, is_empty, key, AnimationClip {name,id,length}, curve, node_count, clip_id | fixed rows, curve, section, hash | clip and key ranges borrow model |
| AnimatedModel {geometry}, read, node_count, joint_count, clip_count, node, rest_pose, parent, joint, binding, weights, clip | animation, section | geometry plus eight sections checked together |
| Animation, Motion, animation::write | write_animation | writer owns names and descriptors, K validates before returning |
| OwnedAnimatedModel::read, view, bytes | ranges, view | retain one original allocation with 14 offsets, lend without revalidation |
| skeleton::Matrix::IDENTITY, of, point, times, compose | matrix, point, times, compose | caller grants worlds and palette, K checks finiteness in write order |
| ASSET_BUNDLE_MAGIC, AssetFamily, FamilyMetrics, AssetBundle {families,records}, encode, decode, select, records_for, family_metrics | EXASBND1, bundle, select, digests, metrics | K controls digest order, deduplication, admission and counts, bundle owns copied bytes |
| START, KEPT, Shelf::ready, arrays, entry, entries, keep, kept, owners, seeded, seed, find, placed, Owned, Found, Placed | shared shelf bytes, keep, owners, search, find | shelf retains catalogue and eight registrations, arrival alone publishes readiness |
| Arrival::begin, models, seed, bound, wanted, missing, record, animated_record, take_record, is_complete, step, rows, visits, Target, Write, Missed | begin, waiting, admit, take, step, target and refusal words | K controls pending slots, validation, seal and credit. Host holds loans to original allocations, executes write requests and releases on cancellation or transfer |
| asset_refusals_wasm::verdicts, model_verdicts, motion_counts | replay exports | test driver owns fixture bytes |

The adapter and oracle are scaffolding. Their line counts are recorded after
implementation and excluded from the port.
