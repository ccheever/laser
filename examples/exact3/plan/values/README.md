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

The lead's reader, writer, error handling and pool run in K. The adapter
takes plan rows and names from Rust and calls Rust Plan::list_maximum
for the limit in each type row. These inputs belong to the schema and
semantics groups. K applies the limits and decides the first mismatch.
Only the page and scalar subset has a wasm32 build. See BLOCKERS.md
for the freestanding arena reproducer.

The Rust transport checks lengths and indices with checked conversions.
The generated bindings reject a slice wider than u32. A field lookup
returns PLAN_NONE for a missing field and PLAN_NONE−1 for a refused
type projection. The Rust adapter panics on the latter. A failed
typed, conforms or mismatch request also restores the Rust panic.
Recursive Rust marshalling and temporary copies remain costs of this
experiment. The K traversals use explicit stacks. Keep shipping Rust.

## Reproduction

Run these commands from the values directory. Set LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR and CARGO_TARGET_DIR in the environment. Supply K_PIN
or LASER_PIN for that binary. Otherwise the driver reads the revision
from LASER_REPO or the checkout containing LASER. The full
check needs RUST_TREE pointing to the pinned Exact3 tree and either
its Git metadata or EXACT3_PIN. Use its pinned Rust toolchain, cached
Cargo dependencies, a C11 compiler, Python 3.9 or later, Git, Node and
kmutate on PATH. The build-only command needs neither kmutate nor Cargo.

```sh
./check.sh build
./check.sh
./check.sh bench
./check.sh ownerbench
```

The build command works without RUST_TREE. Both checks use temporary
outputs under CARGO_TARGET_DIR/plan-values-scratch. The full check
produces values/evidence.json there. The build receipt is under build/.
The driver leaves tracked evidence in place. For the lead's disposable
copy that omits evidence.json it also creates that missing file. Copy
the full receipt back explicitly when publishing fresh evidence. A full
rerun reports drift in the Lean counts, source audit, vectors, runtime
trace, mutation results, coverage or Rust versions. A compiler revision
mismatch fails the check. The Rust harness links only the artifacts
reported by Cargo for the current invocation.

The full run builds the original Rust library offline and checks all
harvested bytes against committed gzip fixtures. It verifies with Lean,
builds standalone, imported and owner variants, runs three-arm K tests,
checks page Wasm with Node and requires each targeted fault to fail its
intended test. It links the generated owner into a scratch workspace
with the unmodified Rust tests. In a separate native diagnostic pass,
oracle/replay.py --trace counts function entries in generated C and
rejects unvisited values functions. These counts measure the vector and
control replay. The dependent projection marker separately shows that
the Rust dependent entered the K bridge.

Number equality uses Rust Value comparisons as the oracle. Both signed
zeros compare equal and each NaN compares unequal to itself. Compare
arithmetic NaN results by class. Encoding transports supplied bits, so
its vectors preserve signed zeros and NaN payloads exactly.

The full check runs kmutate on every file in order and on the owner
binding, with seed 1, up to 40 edits per file and two workers. It stages
a private copy of the lead dependencies and resolves numeric links to
ordinary files. For example, from the plan directory with TMPDIR set
to writable scratch, one individual sample is

```sh
kmutate values/page.lsrk --root . --seed 1 --max 40 --jobs 2 --run 'python3 values/oracle/replay.py'
```

The values runner reads only the copy's K sources and checks all twelve
fixture sets and the K controls. Numeric modules use the exact-num
snapshot in oracle/num with 186 tests, including the numeric vectors.
The driver checks every count against oracle/kmutate.tsv and matches
each survivor's file, line and edit to mutation-survivors.tsv. Unexpected
survivors, timeouts and missing samples fail the run. In the native
mutation replay each generated while loop has a visit counter. Going
past one million visits to a single loop on this fixed corpus fails
the test, catching non-advancing free-list and tree walks before a
wall-clock timeout. This instrumentation is absent from the library,
the runtime trace and the three-arm tests. Per-file logs and
results stay in the scratch values/mutations directory.

The benchmark commands cover page background, list round trip,
first mismatch and publication, cloning, reading and dropping a shared
string. Run ownerbench after the full check with the same target directory.

Scaffolding is excluded from coverage. Physical line counts from wc are
1017 Rust lines for harvesting and benchmarks, 868 K replay and control
lines, 39 JavaScript Wasm lines, 571 Python driver and audit lines
and 17 launcher lines. The numeric test snapshot adds 1097 K lines
and a 23-line Python runner. The adapter has 851 Rust lines, 142 Python
lines including scratch test installation and 17 K owner binding lines.
Another 182 K lines in bridge.lsrk marshal the integrated calls. Probes
under repro/ are isolated from the build. Generated bindings are build
output.
