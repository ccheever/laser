# Collection API study

[observed] Stock workspace resolution stops at
`can't checkout from 'https://github.com/expo/ibex3': you are in the offline mode (--offline)`.
A smaller workspace using the same Rust sources passed 15 unit, 12
origin, 17 packet and 25 source tests. No fetch was needed.
The installed Rust toolchain splits rlib and rmeta. Passing both to rustc
resolved the initial "only metadata stub found" linker error.

[observed] The rollback slice uses scalar inputs and stack records only.
All 10,000 seeded comparisons, one three-arm test and one Wasm replay
passed. Lean approved 7/7 sites. An exclusive upper bound failed the
same test on all arms. The error payload reuses both input versions.

[inferred] Measure repeated version checks and a data-dependent collection
workload in release mode. Alternate Rust and K, check all outputs, report
elapsed samples and memory without a replacement claim.

[observed] Permanent numbers and FNV digest passed 1,000 random collections.
Five evolution tests passed on three arms and Wasm. A reversed selection
mutation survived the order-independence check alone. Adding the expected
digest (8826854337611662971) caught it. Four mutations now fail.
The small-schema selection scan has quadratic cost and no sorting allocation.
store.lsrk mirrors only the store constants and refusal mapping needed here.
The directory and space_table examples informed reserve-before-publish
and equality after lookup. Freestanding Wasm lacks LaserArena (see lane
BLOCKERS.md), so K allocates offsets in leased words instead.

[observed] K streams length-prefixed UTF-8 parts into a 64-word SHA-256
schedule. The constants come from std/sha256.lsr. All 1,024 seeded digest
comparisons passed, including multi-block inputs and empty iterators.
The native and Wasm builds approved 163/249 sites with evolution included.
A u64 shift with a compound u32 count needed a named u32 binding.

[observed] number.lsrk adapts the exact division path from
examples/decimal/decimal.lsrk. The source grammar excludes leading plus,
leading zeroes and missing digits. Saturating exponent growth above ten
billion suffices for a u32-length significand. Nonzero remainder or a
discarded bit rejects integral numbers. All 15,171 Rust comparisons passed,
including million-byte inputs. The stack workspaces cost 960 bytes plus
locals. Omitting the fast path simplifies exactness at a speed cost.

[observed] All 6,532 framing comparisons matched Rust for the packet
fixtures, every truncation, appended bytes and seeded byte mutations.
The structural run passed 17 three-arm and Wasm tests with 794/1346
approved sites. Scratch links defer vector reservation until each item
has decoded, at a cost of two extra words per item. Byte strings use a
packed length and eight bytes per word. Refusal tags 24 and 25 remain
retired. The oracle fixtures also run Rust's seeded failures, whose
messages such as "decoder accepted a trailing byte" are expected.

## Revised evidence rules

[observed] After merging ede7efbc the lane compiler pin remained
af0e038d40604495d1dd9d5f1d0fccee0baa4487. The merged base directory
has no numbered release yet. The vector harvester compiles copies of the
Rust test drivers with observation points, linking unmodified libraries.
Source allocation metering excludes the observer. The origin observer
records calls either side of the Rust tests' mutations, with the original
port's response as the reference. The 1,440-case run observed 237 commits,
124 committed sets and 126 missing-key refusals.

[observed] The first revised check passed all 31 laser tests, 17 Wasm
tests and ten mutations. Lean approved 896/1622 sites on both targets.
The harness stores one little-endian operation byte, three u32 words
(input length, error, answer length) and both payloads. Equal stateless
vectors can share one replay. Generated fixture inputs and actual replay
counts are separate fields in evidence.json.

[observed] The adapter makes a separate scratch workspace, forwards through
generated K bindings and keeps tests unchanged. The first run replaced
digest_id, source::number::convert and Descriptor::validate_owners.
All 69 API tests and 313 exact-collection tests passed, with 18 ignored.
The dependent count includes one compile-fail doctest. Its SQLite, web,
file and memory backends remain Rust. The adapter concatenates string
parts for FFI and therefore bounds their total to a single slice.

The descriptor and validation replay passed 74 three-arm tests. Native K
matched 9,152 vectors after adding source conversion. Source plans hold
resolved slots and field metadata. A counted input supplies arity before
field decoding, so this representation has different visitation behavior
from a callback iterator. Refusal rewinds staged words. At present, 256
hash buckets cap initial storage and make collision chains linear in the
worst case. The ordered-key encoder shrinks each reservation on success.

[observed] Freestanding Wasm failed to link "__multi3" for checked u64
text charges. Widening the two known-u32 lengths and multiplying them
with explicit wrapping semantics fixed that failure. Both targets approved
1,210 of 2,542 sites in this build. The 17 Wasm tests passed. Compiler
update 1 adds flat integer record imports. Calls sharing CaReader across
records and wire still pass editable records. The join remains necessary.
The compiler changed during a long vector run. A subsequent full run
must certify the new pin.

## Early implementation

[observed] The compiler moved to dc92ac9bdf9c69cb80b57c2959c232341494323a.
Flat integer record declarations can now be imported. Editable record
arguments still cannot cross the module boundary. For example, wire and
records pass CaReader and CaWriter in both directions. The directory
cursor contains records and the map contains a flag. Keep the one types
file and ordered join. There is no numbered base snapshot or store API
implementation in this merge.

K supplies the functions normally provided by Vec, a collision-checked
key table, ordered leaves, packed UTF-8 comparison and storage, decimal
conversion, SHA-256, formatting, and bounded byte readers and writers.
store.lsrk mirrors the needed exact-store-api limits and refusal mapping.
Layout requests replace calls to the Rust Access trait. A host returns
the result of a multi-key read or a single-entry range probe. A request
has no callback continuation after an I/O failure. The Rust trait has
no separate cancellation event. Discarding an unpublished session drops
its pending writes.

[observed] The Unicode Debug range boundaries in messages.lsrk are data
from the reference Rust toolchain. Starting at U+0080, record the scalar
when the predicate char::escape_debug().count() != 1 changes. K uses a
binary search on those little-endian u32 boundaries and handles ASCII
escapes directly. ProductLinks diagnostics include combining characters,
controls and quotes. OtherApp prints raw strings. The table depends on
the Unicode version of the reference compiler.

[observed] K stages edits in statement order and combines repeated keys.
A missing key, stale expected operation, duplicate Add and failed Set
are different results. A fence persists until successful reopen. A
projected origin uses primary-to-position and position-to-row indexes.
The original tests predominantly use primary order. The private work
driver counts a head read, four visits per staged point and a head plus
one visit per committed key. There is no evidence for concurrent use.
A successful edit keeps earlier row storage in the session. Empty leaves
are recycled but old arena prefixes are only reclaimed at session reset.
This can use more retained memory than Rust in a long-lived origin.
The ordered implementation uses one comparator for byte handles and
another for u32. Equality of opaque payloads means identity of handles.

[observed] Forward source requests distinguish an absent next item from
a null option. The first field refusal is saved until the arity check,
which stops at the first extra field. The oracle captured the original
visits for eight counted inputs. The largest duplicate input is over
16 MiB. Both implementations stop after two records. Rust's global
allocator meter covers Rust allocations only. It cannot certify the K
lease high-water mark. K also accepts a counted snapshot when the caller
already has one. The two forms share field conversion and key checks.

## Replay limits and failures

[observed] The initial 131072-word Pilot probe of the full generated
origin trace was stopped after more than 15 CPU minutes with no result.
Pilot copies slices across calls. Full unfenced Rust windows make useful
checkpoints for the next chunk. The previous window and returned head
are compared before each checkpoint. The private ascending setup adds
eight distinct keys per call. For Pilot, use independent consecutive
batches with the preceding Rust head and the three batches bracketing
the middle seek for the final operations. This replays their inputs but
does not measure storage work at 8,000 simultaneous rows. Both native
and Wasm run the original uninterrupted histories. Their tests also
check missing and malformed heads and compare visit counts. The work
seed that scans retained rows in Rust stays in the Rust driver.

[observed] The first Wasm link of source metering failed with undefined
symbol __multi3. Widening the two u32 operands before the wrapping u64
product avoids overflow and links on both targets. A nested forward
fixture loop failed Lean cutpoint checking. Moving the inner traversal
to ca_feed_record certified it. A hyphenated module stem produced an
invalid C symbol. The long fixture runner now uses plain identifiers.

[observed] The default fixed-array bound rejected a 16 MiB buffer. Raw
literal slices worked. The separate scalar UTF-8 and copy loops on a
4 MiB row exceed the test driver's 5,000,000 fuel. The wide profile
uses groups of four ASCII bytes and eight-byte packed copies. The scalar
suffix still checks all non-ASCII data. A large stack probe returned
an empty sanitizer result on the default stack. Raising the test
process soft stack limit to 64 MiB allowed the complete batch case,
including the unchanged read after refusal, to run on all arms.
Reproducers and the exact diagnostics are in the lane BLOCKERS.md.

[observed] A repost guard mutation survived the stale-head history
because the expected head was already wrong. The current-head repost
history isolates the last operation comparison. It killed that mutant.
The first layout mutation lookup raised StopIteration because the
selector tested the answer suffix. Restricting it to the input locates
the intended ownership refusal. Mutation runs require the named K test
to fail. Compilation errors are never counted as killed mutations.

## One baseline

The single check.sh bench run used 10,000 calls per sample on the same
two ASCII strings of 16 and 240 bytes. Both implementations returned
2808521681. Samples alternate which implementation runs first. The
combined process reached 3,456 KiB maximum RSS under /usr/bin/time -v.
This includes the launcher and both implementations. There is no
per-language peak estimate.

| Rust ns | K ns |
|---:|---:|
| 1990643 | 21327140 |
| 1988379 | 20581437 |
| 1978690 | 21066687 |
| 1987266 | 21105370 |
| 1980754 | 21608944 |

K was slower in all five pairs. The K boundary checks two borrowed
slices and the scalar SHA-256 implementation feeds bytes individually.
The measurements do not separate those costs. Other lanes were active.

## Reproducibility and process

The inventory counts fields split on LF, including the final empty field
in each file. The evidence writer checks all 22 paths, all 7,283 inventory
lines and all referenced K paths against the lane. The private lease suite
tests exhaustion, retry and first-error retention. One mutation overwrote
the first error. A second published the primary map before reserving space
for the projected map. All three builds rejected both.

An earlier repository check ran npm without disabling its update notifier.
It made one metadata request outside the permitted network scope. The log
records `http fetch GET 200 https://registry.npmjs.org/npm 105ms`.
The crate check uses offline Cargo and does not invoke npm. Further
repository checks used explicit npm offline mode with updates disabled.

## Compiler update 2

The coordinator changed the pin to
378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe while Pilot was still running
the source pages. I stopped the old run after 60 CPU minutes. Its log
was empty. The new compiler resolves calls strictly. It accepted the
joined program. The corrected variable-needle eq_at is now used after
length checks for packet and source answers. The K byte copy, comparison,
key hash and writer access packed words directly to avoid passing the
whole lease through a call for every byte in Pilot.

Cargo output directories for the previous Rust toolchain were set aside.
Fresh stock tests and harvesting with rustc 1.100.1 produced the same
vector file byte for byte. The single baseline was recorded before this
toolchain update, on the previous Rust nightly and dc92ac9b. Keep it as
historical timing only, outside the new correctness evidence. The timing
instruction permits one run.

## Compiler update 3 and shared code

The pin moved to 2f0700f0 while Pilot was still running the previous
source page test after 99 CPU minutes. The test log was empty when
stopped. The previous toolchain's hash stamps cannot be reused. The new
generated suites test the forward and counted entry points separately.
They keep every row live. The comparison serializes into a small reusable
buffer with the same K row writer and compares the count and every byte
against the complete Rust wire reply. Both full ABI runs still serialize
all rows to one output. Only the test process requests that glibc reuse
large heap allocations for Pilot.

The update fixes link failures for checked u64 products in Wasm.
Source text charges now multiply the lengths directly. The new record
imports do not provide a complete module boundary for these mutually
dependent files. The wire dispatcher calls the record decoders and those
decoders call the wire primitives. Shared nested and private state remains
in one join, including the two mutable cursors. No duplicate record
declarations are needed.

The merged checkout has a store API and numbered base snapshot 005.
The port now takes the store limits and refusal numbers from the former
and multibyte validation from the latter. The ASCII prefix avoids making
a Pilot call for each byte. The collection SHA-256 state is incremental
over separate length headers and borrowed parts. Base's digest takes a
single contiguous message, which would require materializing the stream.
The strict exact decimal grammar and integer precision checks also differ
from a general FromStr parser. Both local implementations remain K.

[observed] The first kmutate baseline on update 3 stopped at the Wasm
stack check. Clang reported `stack frame size (135232) exceeds limit
(65536) in 'laser_ca_wide_test'`. The suggested 131072 bytes would not
fit the frame. The build and audit now request 524288. The unchanged
module then passed 18 Wasm tests and 19,589 reference comparisons.
The K-only check also passed without RUST_TREE on both targets.

## Per-file mutation audit

[observed] The first seed-1 sample used one mutation for each of the
20 implementation files with candidates. types.lsrk declares records
only. Seven changes survived. The following lines identify the changed
expression and replacement in the initial kmutate output.

```
boundary.lsrk	16	d==0	true	SURVIVED
descriptor.lsrk	74	h[v]==0 and h[f+2]!=0	true	SURVIVED
records.lsrk	702	true	false	SURVIVED
remedy.lsrk	17	tag==22	true	SURVIVED
source.lsrk	144	!=	==	SURVIVED
store.lsrk	10	code==SAPI_SUPERSEDED-1	false	SURVIVED
validate.lsrk	77	!=	==	SURVIVED
```

[observed] The audit command bypassed the exported adapter entry for
record status. It also missed a private null key, the nested edit
writer's success flag and retired remedy tags. The added K-only checks
exercise those interfaces. The Rust harvester now records valid and
invalid served windows, a same-collection and a foreign deletion, and
six store refusals in oracle/witness.lsrk. The ordinary check compares
those 11 fresh answers and the compressed corpus byte for byte with the
checked-in versions before replay. The 35-test private and supplemental
suite passed under laser test. Per-file audit refusals can include
invalid K produced by the tool. They are reported separately from the
handwritten mutants that must reach a failed assertion.

## Compiler update 4

[observed] The update 3 full page jobs had each used over two CPU
hours without results when 9d7587d8 arrived. The new Pilot shares
slice windows. I stopped both obsolete jobs and regenerated all
pin-dependent evidence. Base 006 has the same text.lsrk bytes as 005.
The synchronous store API dependency is unchanged. The fixed-order
join is still needed for mutually dependent modules. An internal Arena
can now lend its initialized bytes on Wasm. Session objects survive
across calls on both ABIs and still use leased offset storage. A local
Arena cannot keep those roots alive between calls.

[observed] The old per-row comparison failed all three pages on all
arms. The replay envelope has little-endian lengths. The row count
inside the packet is big-endian. The per-row test incorrectly read it
with read_u32_le. With just that read corrected, the probe passed 21/21.
The final two suites each passed 21/21 with ca_write_rows on a full
output buffer. They check the wire bytes directly, with no second
decoder for the count. The first run's summary and failures follow.

```
  FAIL test_ca_page_0: pilot=Ok(0) arm1=`test_ca_page_0 0 0` arm2=`test_ca_page_0 0 0`
  FAIL test_ca_page_1: pilot=Ok(0) arm1=`test_ca_page_1 0 0` arm2=`test_ca_page_1 0 0`
  FAIL test_ca_page_2: pilot=Ok(0) arm1=`test_ca_page_2 0 0` arm2=`test_ca_page_2 0 0`
3-arm parity test pages.lsrk: 18/21 passed (Native -O3 == ASan/UBSan == Pilot) in 24738.19 ms
```

[observed] The 200,000,000 Pilot fuel option is explicit on generated
suites. Both private histories now retain every row at once. The
public origin suite no longer restores checkpoints. All 19 private
and 44 trace tests passed. Fewer tests now cover the same input calls
because each history is one test. No result from earlier split histories
is needed for the final evidence.

[observed] Reviewing Lean residuals by function, kind and source span on
identical joined input, update 4 approved 2,042 of 4,460 scalar sites,
down from 2,047. Two prior residuals disappeared, in sapi_entry and
ca_catalog. Seven sites now keep runtime checks. Two are the store's
sapi_resize move. Two are limb bit lengths in ca_exact. The remaining
three are the bucket offset in ca_remember, the slot offset in
ca_stage_point and the append index in ca_push. Their operands come
from earlier storage or length checks. The runtime guards stay in place.

## Measurements before full integration

[observed] On 9d7587d8 and Rust 1.100.1, the standalone check verified
both targets without a Rust tree. The combined check reran the stock
tests, vector generation, native and Wasm builds, lease suite, Lean and
adapter. I used --resume with the hashes of the ten generated suites and
fault checks run separately on that pin. The regenerated corpus and
extra Rust witnesses matched the committed bytes. All 69 stock tests passed.

| Profile on each target | Functions | Approved | Residual | Vectors per target |
|---|---:|---:|---:|---:|
| Scalar | 361 | 2,042 | 2,418 | 19,589 |
| Wide | 363 | 2,055 | 2,437 | 19,589 |

Both Wasm profiles also passed 18 standalone checks. The ten generated
suites had 1,377 test executions, covering 16,782 required events after
identical stateless cases were shared. The supplemental suite had 35
executions including 11 additional Rust cases. Shared tests repeat across
suites. All 30 handwritten mutants failed the intended execution checks.
The separate audit sampled one fault per eligible implementation file.
It rejected 18 at execution and two at parsing. The latter changed the
exclusive bounds in ordered.lsrk and schema.lsrk into invalid syntax.
There were no remaining sampled survivors. This small sample does not
establish exhaustive branch coverage.

[observed] The adapter passed 69 API tests and 313 exact-collection
tests, including one compile-fail doctest. The dependent ignored 18.
Four complete files, 533 Rust lines, have whole-file integration.
Nine other source files have three-arm differential evidence. Their
integrated Rust bodies still run in whole or part. The private allocator
meter observes only Rust. K retires old payloads until the session
resets and has no long-run reclamation measurement. Projection modes
outside the Rust fixtures and new combinations of layout marks have
weaker coverage. No result here establishes production readiness.

The final repository check ran with npm offline and its update
notifier disabled. Caps passed, all 22 cap tests passed, issue
formatting passed and 1,840 references checked without errors.

## Runtime integration on the update 4 compiler

[observed] The earlier adapter left nine source files below rung 3.
The integration workspace now hands decisions in those files to K.
The mapping in README.md lists the ABI entry points and host obligations.
The integrated test sources are the originals. The scratch generator
retains public declarations and trait glue. It deletes source/number.rs.
K receives typed fields, including invalid values, before any wire
encoding. There is no serde, Rust SHA-256 or Rust decimal fallback.

[observed] The Rust interface has callbacks with an open set of possible
implementations. A K request and completion pair works for those cases.
For ordering, Rust supplies the result of an Ord comparison and moves
the opaque owned payload. K selects the next candidate, insertion slot,
split and both cursor ends. Reads through the shared origin interface
borrow a mutable scratch suffix under a Rust mutex. The initial RefCell
prototype lost Sync. The common public client now requires both Send and
Sync. The caller still lends capacity and supplies external Access I/O.
When a layout write fits but reserving the next probe fails, retry needs
the old pending count. A short-lease test checks that exact point. Two
further tests cover multiple marks before schema validation and a later
matching summary for the same slot.

[observed] Numeric equality, validity and rollback are runtime requests.
The original constructor can still pack constant fields. The five
evolution calls that now cross the ABI cannot be used in Rust const
expressions. Consuming a generic Map returns an adapter drain iterator.
These differences matter for callers outside the tested dependency.
The generic facade stores opaque payloads in Rust leaves, while the
origin and standalone K map own their indexes and links within the lease.
Old origin payloads accumulate until reset. There is no measurement of
steady-state memory under indefinite replacement.

[observed] Streaming digest input originally required concatenation,
which would have imposed an aggregate u32 length cap. The adapter now
lends one string per call. The state consists of eight chaining words,
the sixteen pending block words and a u64 byte counter. The test splits
the next length prefix across a block boundary. Both K forms compare
with the same reference hash. An oversized part reports its length to
K without attempting to pass a slice outside the portable ABI.

[observed] The original forward duplicate check kept 32 buckets and
the counted version capped them at 256. Long distinct streams would
grow the chains even at normal hash dispersion. Both versions now
double the bucket array at two entries per bucket and relinks the old
nodes after reserving the new array. Counted inputs reserve for at most 32 rows
until the table starts to fill. Full
key equality handles collisions. The K-only growth case forces a short
lease, retries and looks up every existing key. This change addresses
growth under ordinary inputs. Deliberately colliding hashes can still
make a long chain. No performance claim follows from the change.

## Failures found during integration

[observed] The first transport copied full typed strings before the K
key-width guard and allocated temporary heap vectors. The dependent
reported four failures. The relevant output was

```
compound_remove_refuses_before_allocating_key_components
  left: [(17, 8896), (21, 9188)]
 right: [(0, 0), (22, 9148)]
road_port_bounds_oversize_put_prefix_allocations
oversize prefix added at least 4096 bytes
road_port_rejects_oversize_remove_keys_before_allocating_for_encoding
largest allocation for a 1048576-byte component
  left: 2097328
 right: 0
replacing_a_ranked_page_keeps_only_one_old_inline_body_at_a_time
prior inline bodies were retained: peak 4196276, retained 808
```

[observed] The adapter now uses inline storage with heap spill, transports
only lengths for oversized key components and lifts borrowed strings
from offsets after K validates the packet. The focused run measured zero
calls and bytes for the local refusal. The bound and control paths both
made four calls for 220 bytes. In the four-row replacement case the new
peak was 2,098,868 bytes, with 808 retained. An intermediate source view
also exceeded the 48-allocation budget with 51. A 64-entry inline loan
table and 1,024-word inline buffer, both able to spill, fixed that case.
The allocation meter counts Rust allocations. These numbers do not
measure K high-water usage inside a loan.

[observed] The pinned toolchain printed U+0558 literally. The previous
K debug table escaped it. oracle/unicode.rs generates the new ranges
and the native comparison exercises every scalar. Dynamic eq_at has
positive, negative and short suffix probes. The preflight compares
vendored text with the latest snapshot and checks joined names, f32
and Slice[i64]. Standard builds check undeclared calls. The Wasm stack
setting described above remains necessary.

[observed] An early escape-chunk skip was invisible until a 502-NUL
input was added. The final adapter requests source conversion directly
through ca_view. A skipped ca_require also survived until a Vec<bool>
claimed two elements with only one invalid byte left. The reference
rejects length before the tag. The bypass driver checks its discovered
entry set against the committed list and compares the normal client
before trying any of these faults.

[observed] The additional seed-1 audit produced the following survivors
before the supplemental tests were expanded. Some line numbers moved.

```
evolution.lsrk   61   or                 and
generic.lsrk     95   cursor exhausted   false
lib.lsrk        102   s[i]>=128          true
origin.lsrk     246   seq==o.seq         false
projection.lsrk  23   i==CA_NONE         true
session.lsrk     53   stage==0           true
storage.lsrk     41   d==0               true
boundary.lsrk    37   >                  >=
```

These prompted tests for partial field tuples, cursor exhaustion, edit
rewind, projected slot lookup, typed staging, empty catalog validation
and a four-byte debug scalar. The ASCII prefix optimization is equivalent
under the mutation. See mutation-survivors.tsv. Intermediate verification
runs were interrupted to rebuild after the fixes. A terminated process
contributes no evidence. Only matching input, compiler and successful
log hashes may be reused.


[observed] The first attempt to grow the counted table allocated its
entire declared size after reading just the second record. That changed
the first failure on the large duplicate case. The three builds reported

```
FAIL test_ca_stop_after_duplicate: pilot=Ok(0) arm1=`test_ca_stop_after_duplicate 0 0` arm2=`test_ca_stop_after_duplicate 0 0`
oversize.lsrk: 19/20 passed
```

The counted and forward versions now share ca_grow_keys. The original
4,096-word lease and 4,096-byte output buffer are unchanged. The
served-window input already has its completed rows resident and uses
the known length to size its table.

[observed] The unchanged oversize suite passed 20/20 on all three
builds after that correction. Moving the growth function also changed
the forward.lsrk sample. The fault `h[state+9]!=2` to `false` on line
81 survived legal iterator traces. A K-only protocol test now sends a
field end while K awaits a row and checks CA_TAG and suffix release.

## Full check after integration

[observed] The reference tree remained unchanged. The stock run passed
69 tests. Rust regenerated the 19,589 vectors and 11 additional private
witnesses byte for byte. After sharing identical stateless comparisons,
16,782 events were required and replayed. Each complete history stayed
live, including both the 1,000-row and 8,000-row histories. The ten
generated suites passed 1,377 test executions, and the supplemental suite
passed 62. These include repeated tests from linked modules. Both
ownership faults, both complexity faults and 26 other targeted faults
failed the intended execution checks. The first ownership fault also
failed three other assertions.

Both profiles matched all 19,589 vectors on each target. Each Wasm
profile also passed 18 exported tests. The following Lean counts are
the same for native64 and wasm32. Residual guards still execute.

| Profile | Functions | Approved | Residual |
|---|---:|---:|---:|
| Scalar | 401 | 2,393 | 2,797 |
| Wide | 403 | 2,406 | 2,816 |

[observed] The native oracle compared 10,000 rollback pairs, 1,000
field digests, 1,024 SHA-256 IDs in each form, all 1,112,064 Unicode
scalars, 3,015,171 numeric conversions and 6,532 fixed structural packet
comparisons. The numeric count includes one million generated decimals
per numeric scalar. A further million generated packets per record tag
ran through both structural and checked decoding. All 44 typed-reader
runs compared one million inputs apiece, including the remaining bytes
on failure. One million layout cases included 331,018 successful reads,
109,843 paged cases and 286,337 successful fills. The evidence records
the per-entry counts and both outcomes. These generated comparisons
run on native code. The committed corpus also runs under Pilot, the
sanitizer and Wasm.

The combined run used a fresh Cargo target and reused hash-verified
successful work with `--resume`. The oversize suite and hand-written
fault jobs ran alongside the other suites with the same compiler,
generated programs and vectors. The Rust-free verification also joined
byte-identical modules with the reference tree unset. The earlier
benchmark above remains the single historical measurement. It does
not measure this revision or the integrated control flow.

[observed] The final per-file sweep visited 27 first-party modules.
types.lsrk had no candidates. With seed 1 and one sample per eligible
file, 23 faults failed execution and the two invalid loop ranges in
ordered.lsrk and schema.lsrk failed parsing. The only equivalent change
is the ASCII prefix optimization recorded in mutation-survivors.tsv.
The illegal forward completion now fails its test when the guard is
removed. The sample leaves untested mutations and combinations of
public inputs.

[observed] The integrated run passed the 69 API tests and 313
exact-collection tests, including the compile-fail doctest. The dependent
ignored 18 tests. With no skip the common client matched Rust. Skipping
the 27 entries individually yielded 14 different outputs and 13 client
failures. The final streaming client also matched a million generated
inputs each for Plan.convert, Plan.convert_flat, Vec<Option<Value>>::read
and Option<Value>::read. The final offline repository check passed all
22 cap tests, issue formatting and 1,840 reference checks.

## Clean checkout review after the integration merge

[observed] I merged 49a000de2, read the compiler updates and Rust-side
audit notes, and ran the full check with the pinned Rust 1.100.1 and
Laser 9d7587d8. The merged checkout passed. The earlier inventory counted
an empty segment after each final newline. Counting line feeds with
`wc -l` gives 3,619 source lines and 3,642 test lines. All nine Rust
test files are replayed. The five evolution cases also have K tests.
The coverage check compares the list and counts with the pinned tree
and searches the checkout for duplicate Rust paths.

[observed] The original layout probe rejected any key under seven bytes.
Rust accepts six bytes for a local adoption. An all-255 prefix has no
successor. Changing a family requires byte six only when a probe is
needed. The old field-key path also reported a length error for a
short key. K now reports the failed index, slice end or missing prefix
successor separately. The host translates each to the corresponding
panic. Filling a missing slot after a valid summary consumes the value
before the panic. Invalid bytes can prevent the assignment altogether.
The common public client records the message, remaining iterator
length and mutated row. It also checks unchanged summaries and missing
fields before a key is required. K tests use synthetic counts at and
above u32::MAX to test overflow without a four-GiB allocation.

[observed] The first draft of the stock probe failed with E0599
(`pop_first` requires a unit payload) and then E0382 (`c` moved into
the descriptor). The corrected probe uses Set for pop_first and borrows
the collection through slice::from_ref. Formatting standalone adapter
fragments required rustfmt's skip_children option because their test
modules live in the reference workspace. The compiler lacks a --version
subcommand. Evidence takes the compiler revision from K_PIN, checks the
pin file when available, and invokes rustc for its version.

[observed] On the archive of 0ab614d0b the first new per-file audit
reported the following survivor.

```text
SURVIVED generic.lsrk:112  a[0]==a[2] and a[3]==0 -> false
```

The cursor can move from the last slot of a leaf to the first slot of
the next after checking its end. A range ending at that first slot must
already be exhausted. The added test exercises both slot zero and slot
one as the exclusive end. The public comparison uses 80 ascending keys
and checks the ranges 63..64 and 63..65. This change only adds tests.

[observed] The first archive and its parallel audit both ended with
`AssertionError: ['generic.lsrk']`. The updated archive of 54c5052ef
refused the identical fault with `Error: laser_test_ca_cursor_excludes_next_leaf`.
The final sweep covered 27 implementation files, using one sampled
mutation per eligible file. Of 26 changes, 21 compiled and failed at
execution. Four invalid loop ranges in apart, boundary, ordered and
schema failed with `expected exclusive upper bound`. The sole surviving
change is the equivalent UTF-8 prefix check in mutation-survivors.tsv.
The type declarations have no candidate. All 30 separate targeted
mutations failed their intended execution checks.

[observed] Both review trees were extracted with `git archive HEAD`
piped to tar. Each ran `./check.sh k` with RUST_TREE and EXACT3_BASE
unset. Lean verification and native and Wasm builds passed, and the
joined programs matched the full run byte for byte. The full command
was `./check.sh --resume`. The first archive reran all ten generated
suites. The second used a fresh Cargo target and reused their matching
input, pin and output hashes and the hand-seeded fault logs. The new
per-file sweep ran concurrently in that target. The supplemental suite
ran again, including the new cursor case. The total is 1,377 generated
plus 69 supplemental test executions. Both profiles matched every one
of 19,589 vectors on each target. Each Wasm profile also passed its 18
exported tests. The final Lean counts were identical on the two targets.

| Profile | Functions | Approved | Residual |
|---|---:|---:|---:|
| Scalar | 401 | 2,396 | 2,809 |
| Wide | 403 | 2,409 | 2,828 |

[observed] The bounds client matched all 39 returned results and 25
caught panics, including the preceding mutations and cursor progress.
K also tests the closed map's lazy insertion, equality, extension,
clear, page reuse and empty put versus delete. The opaque generic map
now queries K for cardinality and emptiness. The stock and substituted
clients agreed on the range boundaries, repeated insertion, supplier
failure, equality, removal and set operations. Host callbacks and opaque
payload storage remain in Rust. Packet lengths and lease offsets cross
a u32 ABI. Checked conversions replace unchecked count casts. A host
capacity beyond that ABI remains a limit. No second benchmark was run.

[observed] The final full command passed on Linux x86-64. The stock
and substituted API each passed 69 tests. The exact-collection dependent
passed 313 with 18 ignored. Each of four generated source and sequence
comparisons matched one million inputs. Individually skipping each of
the 27 runtime calls yielded 12 mismatches and 15 failed clients. The
first and final archive trees each contained 46,447 entries. A manifest
of paths, file modes, SHA-256 contents and symlink targets matched before
and after each run. The final manifest SHA-256 was
`c4f35b88baeca2fd77d3b6643f3a3bc85a567c64934c4435c8cae0b55e658d17`.
The check writes evidence under the external target directory. I copied
the verified result into the working checkout afterward. macOS arm64
was unavailable for execution.

## Independent audit follow-up on compiler update 5

[observed] The branch fast-forwarded to the audited revision 513a16a27.
The independent reviewer found no different public result and confirmed
the file inventory. Its Mac run stopped during native comparison. This
lane uses Linux x86-64. The newest compiler section and environment
selected 91ed8193 with the updated Lean checker. The unmodified pinned
Rust reference remained at fa6a2bcc with rustc 1.100.1.

[observed] The initial control for the open envelope returned Tag for
01 02 as both Batch and Receipt. For a matching tag without a payload
it returned Length. With m7 the new open-envelope test fails. The
first-field duplicate and tie-rounding tests also failed on m4 and m2.
See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for all eight fault controls
and the deliberate S1 fallback. A status of survived for the reads
site on that separate fallback is how the detector observes the missing
call. The ordinary adapter allows no such result.

[observed] The first wider sweep failed on the following files. The
previous ASCII-prefix change already had an equivalence record.

```text
AssertionError: ['forward.lsrk', 'source.lsrk', 'bulk.lsrk', 'codec.lsrk', 'evolution.lsrk', 'generic.lsrk', 'layout.lsrk', 'projection.lsrk', 'session.lsrk', 'storage.lsrk', 'view.lsrk']
```

The first draft of the new guard tests got two compiler diagnostics.
Explicit parentheses fixed LSR0010, mixing operator precedence classes.
LSR0105 reported that take returned Slice where MutSlice was expected.
To observe a short output without an editable subslice I placed the
allocation cursor one word too close to the end and moved the writer's
initial offset one byte past the last fitting start. The rerun verified
the expected failure and cursor positions. All supplemental checks run
together under the three arms. Each sampled fault also runs its file's
guard tests on Wasm.

[observed] The final sweep from the archive sampled two faults per
eligible file with seed 1. It visited 27 files, of which types.lsrk had
no candidate. Of the 52 changes, 44 failed execution, five produced
invalid loop ranges and three were equivalent. The loop diagnostics
were all `expected exclusive upper bound` in apart, boundary, digest,
ordered and schema. Equivalent changes select the byte-copy routine
at 4096 bytes, start UTF-8 validation earlier or change an unused field
on the temporary record for layout editing. These cases are documented
in mutation-survivors.tsv. This is a sample. It cannot certify every
possible mutation of the crate.

[observed] The generated suites and the separate fault scripts ran in
the lane's output directory before the final clean archive run. The
archive ran ./check.sh --resume. It regenerated the programs and
verified hashes of the K, pin and successful logs before using the ten
suite results. The per-file audit ran concurrently and re-executed
the Wasm tests on every copy. It reused compiled Wasm binaries only
for identical joined source, compiler hash and revision, including
the focused reruns. The stock and substituted clients, generated inputs,
control programs, supplemental suite, Lean verification and both full
build profiles run again inside the archive.

[observed] With RUST_TREE, EXACT3_BASE and KPORT unset, ./check.sh k
passed in the clean archive. Both joined programs matched the full
run byte for byte. The scalar and wide profiles each matched all
19,589 vectors on each target. Both Wasm builds also passed 23 exported
tests. The 1,427 executions across the ten suites and 89 supplemental
executions passed on all three arms. Repeated module tests count once
in each suite that compiled them.

[observed] Native64 and wasm32 had the same Lean counts. Each profile
now contains five more test functions than the previous run. Each
has 32 more approved sites and nine more residual checks. Both the
programs and the toolchain changed between runs.

| Profile | Functions | Approved | Residual |
|---|---:|---:|---:|
| Scalar | 406 | 2,428 | 2,818 |
| Wide | 408 | 2,441 | 2,837 |

[observed] The update 5 check passed in a clean archive of 4393450d6.
Stock and integrated API runs passed 69 tests each. The dependent
passed 313 with 18 ignored. Each of the four source and sequence
comparisons matched a million generated inputs. Skipping entire entries
produced 10 mismatches and 17 client failures. Skipping individual call
sites produced 25 mismatches and 19 client failures. The S1 copy alone
showed a mismatch for the shared entry and no effect at the restored
reads site. All 30 targeted faults and eight reviewer seeds were caught.

[observed] The stack limit was 65,536 KiB. A manifest covering paths,
regular file modes, content hashes and symlink targets matched across
all 54,706 archive entries before and after the checks. Its SHA-256 was
`4bd3340ac5c75699dbac93a2fb6ce9e7625fbef7fc1cd04011dbe6c56a782255`.
The generated evidence was then copied to the checkout unchanged.
