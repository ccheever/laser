# Plan values

Experimental group interface for the pinned exact-plan. See ../PLAN.md for
join order. The tables describe the K contract. See coverage.csv for the
integrated subset of each file and evidence.json for checks at each rung.

The caller owns a Page word and borrows its field name for one synchronous
lookup. The session owns a value store, with one exclusive editor for its
slots, generations, reference counts, free lists, text and child links.
The two words of a PlanValue describe one scalar or one held reference.
Copying a descriptor as a read loan never grants a second hold. Retain
before publishing a copy. Release the last hold through an iterative work
list and return space to the session. A failed construction publishes
nothing. The decoding job owns its temporary stack and interning tables,
charges the root and declared children before traversal and charges each
validated text occurrence. Drop the job on cancellation or unexpected trap.
The plan owner lends validated type, field, limit and name projections.
Formatting and encoding append to the caller's writer with rollback.

### src/shared.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `Str` | `PlanStr` | value store |
| `Str::ptr_eq` | `plan_str_ptr_eq` | value store |
| `Str::as_str` | `plan_str_as_str` | value store |
| `Str::strong_count` | `plan_str_strong_count` | value store |
| `HeapStr` | `PlanHeapStr` | value store |
| `InlineStr` | `PlanInlineStr` | value store |
| `InlineStr::CAP` | `PLAN_INLINE_CAP` | value store |
| `Items` | `PlanItems` | value store |
| `Items::ptr_eq` | `plan_items_ptr_eq` | value store |
| `Items::addr` | `plan_items_addr` | value store |
| `Items::strong_count` | `plan_items_strong_count` | value store |
| `Items::as_slice` | `plan_items_as_slice` | value store |
| `Str::addr` | `plan_str_addr` | value store |

### src/value.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `Value` | `PlanValue` · `Number`, `Bool`, `HeapStr`, `InlineStr`, `Unit`, `Option`, `List`, `Record` | value store |
| `Value::str` | `plan_value_str` | value store |
| `Value::text` | `plan_value_text` | value store |
| `Value::str_shared_for_tests` | `plan_value_str_shared_for_tests` | value store |
| `Value::text_len` | `plan_value_text_len` | value store |
| `Value::is_str` | `plan_value_is_str` | value store |
| `Value::to_shared_str` | `plan_value_to_shared_str` | value store |
| `Value::same_str` | `plan_value_same_str` | value store |
| `Value::str_strong_count` | `plan_value_str_strong_count` | value store |
| `Value::str_identity` | `plan_value_str_identity` | value store |
| `Value::some` | `plan_value_some` | value store |
| `Value::NONE` | `PLAN_VALUE_NONE` | value store |
| `Value::record` | `plan_value_record` | value store |
| `Value::list` | `plan_value_list` | value store |
| `Value::as_number` | `plan_value_as_number` | value store |
| `Value::as_str` | `plan_value_as_str` | value store |
| `Value::as_bool` | `plan_value_as_bool` | value store |
| `Value::conforms` | `plan_value_conforms` | value store |
| `Value::typed` | `plan_value_typed` | value store |
| `Value::encode` | `plan_value_encode` | value store |
| `Value::to_bytes` | `plan_value_to_bytes` | value store |
| `Value::decode` | `plan_value_decode` | value store |
| `Value::from_bytes` | `plan_value_from_bytes` | value store |
| `Value::from_bytes_bounded` | `plan_value_from_bytes_bounded` | value store |
| `Plan::field_index` | `plan_field_index` | plan |
| `push_json_number` | `plan_push_json_number` | value store |
| `quote_json` | `plan_quote_json` | value store |
| `untyped_json` | `plan_untyped_json` | value store |

### src/mismatch.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `mismatch` | `plan_mismatch` | value store |

### src/page.rs

| Rust | K counterpart and logical fields or variants | Owner |
| --- | --- | --- |
| `SOURCE` | `PLAN_PAGE_SOURCE` | page |
| `FIELDS` | `PLAN_PAGE_FIELDS` | page |
| `NAVIGATION_TYPES` | `PLAN_PAGE_NAVIGATION_TYPES` | page |
| `GPU_TIERS` | `PLAN_PAGE_GPU_TIERS` | page |
| `Page` | `PlanPage` · `hidden`, `background`, `on_line`, `can_share`, `can_share_files`, `can_share_pictures`, `can_open_files`, `iframe_partition`, `has_focus`, `navigation`, `frozen`, `persisted`, `restores`, `gpu_tier` | page |
| `Page::from_bits` | `plan_page_from_bits` | page |
| `Page::bits` | `plan_page_bits` | page |
| `Page::in_background` | `plan_page_in_background` | page |
| `Page::gpu_tier` | `plan_page_gpu_tier` | page |
| `Page::navigation_type` | `plan_page_navigation_type` | page |
| `Page::visibility_state` | `plan_page_visibility_state` | page |
| `Page::field` | `plan_page_field` | page |

### Traits and conversions

| Rust | K | Owner |
| --- | --- | --- |
| `str_value!`, `Value::from` (&str, String, Str), Default, Debug, PartialEq | plan_value_is_str, plan_value_str, plan_value_from_shared, Unit, plan_value_debug, plan_value_eq | value store |
| `Str` From, Deref, AsRef, Borrow, Piece, Display, Debug, equality with str | plan_str_new, plan_str_as_str, plan_str_push_to, plan_str_debug, plan_str_eq | value store |
| `Items` From (Vec, array, Drain, slice), FromIterator, IntoIterator, Deref, Borrow, AsRef, Default, PartialEq, Debug | plan_items_from, plan_items_iter, plan_items_as_slice, empty items, plan_items_eq, plan_items_debug | value store |
| Str::addr, Clone, Default, Ord, Hash | plan_str_addr, plan_value_retain, empty string, plan_str_cmp, plan_value_str_identity for identity and plan_str_hash for content | value store |
| HeapStr and InlineStr equality, hash and debug | plan_value_eq, plan_str_hash, plan_str_debug | value store |
| Items and Value clone and drop | plan_value_retain, plan_value_release | value store |
| Page Default, Copy, Clone, Eq, Debug | zero word, copy, canonical bits, plan_page_debug | caller |

## Using the group

Join the lead's types, entry, vendor/base/text, reader, writer, debug and
pool in that order, then the files in `order`. Each num_ link refers to
one unchanged module from the vendored exact-num snapshot. Use each
module once in a wider join. The lead's records.py extracts eligible
declarations for native builds. The tests also exercise a standalone
join. Supply type, field, list maximum and name projections from the
validated Plan. A name ID indexes an offset and byte length in the
same lent buffer. No Plan storage or reader cursor is global.

Use `Arena[PlanValuesSlot]` and `Arena[PlanValue]` together. The
shared descriptors in the tables travel as tagged PlanValue words,
including when passed to the Str and Items operations. The top byte
of meta selects number, boolean, shared string, inline string, unit,
option, list or record in order from 0 to 7. Test the tag before
extracting a scalar. The boolean and number accessors return the
payload only, with absence indicated by the tag. Tag 254 continues a
private decode step and 255 refuses. Check the reader error and
budget.exhausted before retry. The store uses a zero payload for
None and immortal empty shared text, distinguished by tag.

Use a live hold in its own store. Item ranges and byte positions are
valid only while that hold is live. Retrieve text by byte index or
append to a writer. Converting a held Str to Value consumes the hold.
Creating a shared Str from Value returns a new hold. The child buffer
passed to plan_items_from either lends or transfers its holds according
to the borrow flag. Release each published result exactly once per hold.
The last release traverses the children without allocating. Drop both
arenas when the session ends.

## What the integration proves

All four source rows now have native K implementations for this pin. Rust still presents the
public Page struct and its constants. K computes the page operations,
debug text and mismatch result. The constants have separate Rust
vectors. The shared store now runs through a persistent native owner.

* In shared.rs, the adapter replaces all production Rust definitions.
  The generated PlanValuesStore owns slots, cells, references, identity,
  order and publication. The Rust test ABI routes calls to its session
  thread so Str remains Send and Sync. Rust caches immutable UTF-8 and
  Value projections for Borrow, Deref and AsRef. Its Arc and Rc protect
  this cache. The K count alone answers strong_count and K decides
  release. The adapter forwards format and hash output to the supplied
  Rust Formatter or Hasher. Neither ArcStr nor ThinArc is used.
* In value.rs, the public enum, its pattern macro, the None constant
  and the original tests remain in Rust. K selects the active payload,
  representation, length, constructor and identity, and owns the
  wire codec, type checks, equality and presentation. The adapter
  translates the resulting tags and indices into the public Rust
  variants, including the Rc required by Option. It keeps a
  lifetime-bound Rust view for Rust consumers. A postorder transport
  independent of the wire codec carries inputs. On decode the adapter
  reuses Rust projections by K handle. No original method body remains.
  The dependent test prints a marker after a successful K projection.
  The driver requires the marker in the dependent test output.

The transport assumes Rust inputs fit u32 lengths. Recursive Rust
marshalling and the temporary copies are costs of this experiment.
The K traversals use explicit stacks. No test-file coverage is claimed
outside the four assigned source rows. Keep shipping Rust.

## Reproduction

With the lane environment sourced, run `./check.sh` here. Other checkouts
can set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and
RUST_TREE directly. Use the pinned Rust toolchain, installed dependencies,
Python 3, Node and an archiver supporting deterministic archives. The
driver rebuilds the Rust oracle offline, checks its bytes against the
committed gzip files, replays all three K builds and rejects seeded faults.
It verifies and builds with Lean, runs the page Wasm module and links
the standalone native owner library into a scratch copy of exact-plan
for both Rust suites. The imported build is checked separately. It writes evidence.json. Run `./check.sh bench` for page
background, list round trip and first mismatch paired samples.
After a successful check run `./check.sh ownerbench` to time publishing,
cloning, reading and dropping a shared string both with the generated
owner directly and with the tested Rust projection adapter.

Scaffolding is excluded from coverage. Physical lines from wc include
873 Rust lines for harvesting and benchmarks, 545 K replay and control
lines, 39 JavaScript Wasm lines, 292 Python driver and audit lines
and 16 launcher lines. The adapter has 831 Rust lines, 134 Python
lines including scratch test installation and 17 K owner binding lines.
Another 179 K lines in bridge.lsrk marshal the integrated calls. Probes
under repro/ are isolated from the build. ABI exports in production files
also serve the standalone tests. Generated bindings are build output.
