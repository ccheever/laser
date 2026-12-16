# Saves port study

## Result sensitivity on the merged 3214567e build

The independent review's Q1 substitution retained the admission call
and slot array. Running a scratch copy of the stock loop after that
call reproduced the identical successful load and the same early
return failure. The [four substituted answers](oracle/adapter/results.py)
distinguished that loop from the real adapter. The ordinary pair
loads at tick 2 with Left 13 and Right 42. A skipped first restore
prints 13 and 0. Changing the parsed tick alone prints 3, 13 and 42.
The two tests use independent changes to the successful result.

Some initial probes changed unused storage. For an unchanged field
gd_field_change can return a count of zero. Editing the reserved row
then left the public outcome unchanged. The final control publishes
one changed field and its count. The check requires a different
adoption transcript. Similarly, an empty move list has no bytes in
the hash. The final held-move test suppresses the returned byte count
on an actual populated list and checks the stock hash distinction.
A broad exploratory filter timed out at 45 seconds. Exact test names
isolate the relevant inputs without a timeout on the full suite.

At the slice boundary, a required size and a growth estimate have
different semantics. Doubling a capacity just above 2^31 exceeded
the ABI width even for a representable requirement. The adapter now
limits that estimate and still refuses the first unrepresentable
request. The unit test covers count conversion, panic, refusal and
retry. The wide frame comparison still uses the stock segmented reader
above u32::MAX. No claim is made for multi-slice writes.

The [mutation verifier](oracle/sweeps.py) covers 23 executable sources.
The remaining file in the join only declares records. The five samples
have 896 outcomes with 24 surviving edits. Three edits have the same
source coordinates and replacement in active.lsrk. The equivalence
table also retains earlier explanations outside the five samples.
The recorded compiler belongs to each sample. Earlier compiler runs
are historical coverage and are not counted as new mutation passes.

## Registration, argument wire values, directories and hierarchy

On 3214567e the [standalone builds](oracle/imports.sh) import
registration, rebuild, pending and argwire from the lead's shared
directory. The lead generates the two Game Data siblings entirely
from K. The Core join takes each provider once through its existing
manifest. The group join uses the same internal projection. Each
native test command names one entry and requires a successful exit
and a positive parity count. All three drivers also execute in Wasm.

[Registration](active.lsrk) accepts a compiled candidate layout only
after comparing the retained rate, page size, list count, IDs and
member counts. A zero result selects the game's open registration.
A failed write has a separate sentinel. The adapter obtains the
candidate from the active game. It uses K's encoded bytes directly
on save and converts the expected wire shape into a typed Shape
on load, restoring the names omitted from the wire. Migration keeps
the saved shape as the starting point and the registered shape as the
destination. The typed transforms remain attached to their own steps.
The probe compares an empty-argument scene with a hierarchy and a
boolean game with a resource and a queued argument against stock Rust.
The scratch binding uses caller locations to isolate registration
calls originating in migration.rs. Skipping one returns Fail(57902).
Replacing the boolean shape with a byte shape changes only the
reported load from accepted to refused in that probe.

[Scalar codecs](scalar.lsrk) run on the registered Rust type. A shape
alone cannot identify a custom normalizing decoder. The adapter
converts the decoded bits into a typed value and the reason into
the static DecodeError label. Encoding handles the primitive type
of the value itself. The generic game supplies all other encodings.
An already erased Calls passed by another group retains its original
decoder. No game identifier comes from untrusted input.

[Events](directories.lsrk) validates structure and separates queue
and held move batches. Each nonzero token holds the start and length
of one event inside its immutable loan. Both the original and the
detached copy die before the loan ends. The emitted prefix comes
from gc_pending_at with tick, player, kind, contact and view restored
from the row. Payload spans, generations and directory positions
never appear as tokens in the output. Old layouts retain their exact
load span. Events canonicalizes the save layout and drops idle move
and anchor extensions. The typed Pending reader still supplies the
private fields and the original diagnostic for malformed input.

For rebuilding, the detached world supplies checked Links entities
and their parent presence in store order. K selects the membership
column and returns committed entity keys. Replacing the result with
a refusal aborts loading. The Tree walk and typed pose and matrix
frames are private. Their existing callbacks still run, including
the query-only Transform fallback. The adapter cannot synthesize
indices into an arena it cannot borrow.

The [generated comparisons](oracle/loans.rs) add one million trials
each for closed registration, membership, scalar encoding, scalar
decoding with exact diagnostics, and event batches. The first
mutation sample missed refusal fields and changes to contact fields.
The final tests inspect all refusal fields, reject trailing data,
exercise a short directory reservation and check held and slotted
pointer bytes plus press and anchor extensions. The final 96 edits
produced 91 refusals. The five remaining edits affect three fields
unused by membership or two unreachable bounds failures. The
[equivalence table](mutation-survivors.tsv) records those invariants.

## Shared arguments and resource claims

The save path uses the lead's [arguments](../shared/arguments.lsrk) and
[payload](../shared/payload.lsrk) files. The [import driver](oracle/imports.lsrk)
uses published records and functions from unchanged siblings in scratch.
The aggregate build already supplies the shared modules. The group build
uses the lead's internal projection once for each, keeping arena parameters
off the C ABI. The new [staging code](staging.lsrk) is identical in both.

For a fixed integer or boolean layout that fits in eight bytes, the
adapter lends little-endian bytes and the offset of the declared pause
field, if any. K keeps the setup word separate from current, decodes
the pending prefix into a detached argument arena and rejects past or
out-of-order ticks. Equal ticks keep their input order. The returned
tick, value and pause columns come from gc_args_at over the live count.
The simulation receives the completed vector after typed decoding.
Rust handles other layouts, wire evolution, validation of game-specific
fields and the final Rc objects.

The first full Core run reported
`input_current::queued_argument_bytes_survive_load_report_checkpoint_and_fork`
at input_current.rs:158. The hashes after stepping were
3808300981173250440 and 13572925348120863960. The test game normalizes
the pause bit during decode. Reading that bit from the original pending
event gave the wrong pause decision even though the saved bytes matched.
The adapter now decodes before insertion, lends K the canonical encoding
and retains the typed object for the matching word. This avoids applying
the decoder twice. Pending retains the original event, as the Rust test
requires. Evolved arguments still use the game's conversion path.
The adapter stage was rerun against the same compiled library.

For ordinary fixed records and byte sequences K owns the detached claim,
marker and sequence count. The adapter obtains the body from the private
slot's public encoder and removes the framing before the loan. K copies
the bytes into a fresh pool with the exact output capacity and reads the
live claim back. A present empty record has a claim. A missing slot has
none. Loading rejects invalid markers, trailing bytes after absence and
truncation. A noncanonical sequence goes to the registered reader for the
original error and offset. A slot change follows successful reader finish.
Content stays on the digest path. The shared type supplies no custom
game operations or persistent World installation.

The [probe](oracle/closed.rs) saves distinct setup and current arguments,
queues a pause and resume at one tick, and includes a computed resource,
a live empty record, a byte vector and an absent resource. It compares all
bytes of three frames against stock Rust. Flipping one bit in the returned
queued word changes only the frame after stepping. A returned load byte
changes both subsequent frames. A flipped resource write changes the first
frame and cancels on subsequent writes of the already flipped value.
The current word edit changes all three frames. The check compares the
exact XOR in every frame.

The first sample exposed insufficient coverage for oversized output
loans. Adding an independent case per loan caught those edits. The
first pool was sized from the input, making reservation refusal hard to
reach. Bounding it by the actual output capacity lets a one-byte-short
loan exercise that refusal. The [final sweep](mutation-shared.tsv) on
3214567e rejected 39 of 40 edits. The only [survivor](mutation-survivors.tsv)
changes the unreachable error return when an index inside the live
prefix is missing. No test forces host allocator exhaustion.

I stopped the first archive and aggregate verification after the compiler
pin changed from 335a4d45 to 3214567e. The old run ended with
`Terminated` and supplied no final receipt. The initial Rust probe also
required the component macro's CARGO_PKG_NAME, Default on its arguments
and Copy for each inline record. The probe now runs under the same package
environment as the other save-check consumers.

## Interface and storage

Directory and layout_graph suggest reserving space before publication.
The portable implementation uses checked offsets into immutable byte
ranges, one exclusive loan for each output, a status and a published
length. Discard all scratch after an error. This gives the same ownership
rule for the decoder, migration report and writer. The adapter lends
buffers and retries on a capacity request. The session owns the backing
memory, including the cost of growth. Default game construction, typed
hooks, cache ownership, candidate lifetime and final publish remain in
Rust. See [the boundary table](README.md) for the corresponding items.

The first import experiment supported only plain integer fields and native
builds. Compiler 335a4d45 supports explicit targets and record calls
across files. The [group plan](../PLAN.md) still specifies an ordered
join for the shared nested, sum and flagged types. It brings in the base
hash, text and LZ code, the shared reader, codec and shape definitions,
Events' input validation and Tree's existing Data index. The two
[report type projections](migration_types.lsrk) use the exact fields
from game/data/types.lsrk. The [migration code](vendor/game/data/migration.lsrk)
is copied unchanged from game/data. No separate external library was
needed. The frame reader, decimal refusal formatter, root fold, graph
walk and loan protocols are local to saves.

## Identity baseline

The workload is Sim::identity_of on the complete 1,918-byte Drift save.
Each timed batch makes 500,000 calls including the generated K boundary
and compares both identity words. The K return is 32 bytes. Neither path
allocates per call. After a warm-up, alternate order and repeat Rust for
a noise control. Timing includes verification of the outputs. Record
wall-clock nanoseconds and peak RSS for the combined process.

| Run | Rust median | K median | Rust control median | Peak KiB |
|---|---:|---:|---:|---:|
| [Identity slice](bench.csv) | 40.51 ms | 18.53 ms | 46.36 ms | 2,304 |
| [Full library](bench-current.csv) | 27.79 ms | 10.19 ms | 27.64 ms | 12,288 |
| [Clean archive](bench-audit.csv) | 47.66 ms | 18.56 ms | 43.05 ms | 11,520 |
| [Update 5](bench-update5.csv) | 26.06 ms | 9.64 ms | 26.63 ms | 11,520 |
| [Update 6](bench-update6.csv) | 26.30 ms | 9.59 ms | 26.29 ms | 10,752 |

The Update 6 identity benchmark ran alongside the comparison. The
fixed-header code is unchanged. This measures neither migration
nor the cost of constructing description rows.

The Update 5 identity sample ran alongside the integrated build. Its
Rust control ranged from 24.64 to 40.74 ms. It measures the
fixed prefix only.

The archive benchmark ran alongside the comparison and mutation jobs.
The Rust control ranged from 24.52 to 68.22 ms. The median paired
difference was 17.55 ms. Given the variation, these samples describe
just this identity workload under load.

The second run used compiler 2f0700f0 and Rust 1.100.1. The median paired
difference was 17.61 ms. The Rust control alone ranged from 26.92 to
28.33 ms. The portable peak measurement includes process setup. The first
baseline used the system timer and the second uses child resource usage.
These shared-host samples do not isolate memory by implementation or
predict end-to-end migration cost. Retain the shipping implementation.

## Differential evidence

The Rust oracle taps all 17 load sites in save_loading and 10 in
save_evolution_017, preserving assertions in separate fixture copies.
The actual integration suites use unchanged tests. The taps compare the
inspection projection at load boundaries. They do not purport to compare
every typed transformation in three-arm replay. Other vectors cover
ordered paths, labels, refusals, save output, root folding and field work.

- 70 identity cases cover every short prefix, invalid magic, version
  limits and seeded words. 92 inspection calls give 56 distinct rows.
  Wasm also checks all 1,918 truncated Drift prefixes and error positions.
- All four complete writes reproduce the bytes from two Rust games,
  compressed and uncompressed. The ten digest vectors use the Rust Data
  hasher and controlled root streams. Integrated game tests exercise the
  actual caches. A one-byte output loan lets the compact decoder validate
  the packet before allocating its expanded size.
- Registration and adoption yield 122 trace rows. Rust still owns the
  declarations and typed compatibility checks. K returns path indices
  in order, rejects invalid paths and chooses a reported-load outcome
  from canonical descriptions and counters.
- All ten removed-field workloads agree in Wasm including field order,
  change counts and work. For 2,048 fields the indexed path charges
  43,010 operations and the seeded linear scan 2,098,176. Three-arm replay
  covers both through 256 fields. Integrated resource tests exercise
  both load routes and sizes. The K Data implementation counts work,
  including the existing report index, before publishing any rows.
- [Evidence](evidence.json) records 226 main optimized/sanitized/Pilot tests,
  17 Rust fixture tests and 2,090 Wasm calls. Lean approved 1,466 of
  2,503 sites on each target, leaving 1,037 residual sites per target.

## Generated comparisons and silent-result audit

The generator uses seed `0x5a7e3d201215` and a separate stream for
capability frames. It prints the seed, index and both full saves and
the capability bytes on the first mismatch. It generates every InputKind
tag byte, all three versions, compact and content entries, differently
ordered and duplicate resources, binary payloads, strings with invalid
UTF-8, line breaks and controls, empty names, maximum length prefixes,
nested shapes around the depth limit, 256 and 257 presses, moves and
anchors. Untrusted counts never size the generator's own allocations.
Two early mistakes in the generator truncated a buffer before changing
its header and selected an index in an empty range. The observed errors
were `the len is 31 but the index is 32` and `remainder with a divisor
of zero`. It now changes header fields first and leaves empty inputs
empty.

The loop stops after one million accepted structural parses. The
following counts are from the Linux run of [generated.rs](oracle/generated.rs).

| Entry | Accepted | Refused |
|---|---:|---:|
| Identity | 2,368,371 | 287,627 |
| Structural parse | 1,000,000 | 1,655,998 |
| Inspect | 324,349 | 2,331,649 |
| Inspect capsule | 324,349 | 2,331,649 |
| Pending input in an otherwise valid frame | 879,969 | 1,776,029 |
| Digest with generated capability frames | 1,759,869 | 896,129 |

The structural oracle is the public Rust compact_save. K reads the
ranges and reconstructs the complete compact save with its own writer.
This checks even the opaque sections omitted by the inspection API.
The two inspection doors compare the argument bytes, both identity
words, metadata, ordered ids and canonical shapes. Pending errors retain
the offset local to that section and bad enum tag. Rust distinguishes a
bad string length from a bad count. On the shared event reader's count
failure, K walks only to the offending prefix to recover that distinction.
The comparison checks the LoadError variant, payload and public text.
K renders save-specific messages through [errors.lsrk](errors.lsrk).
Data supplies the decoder formatter. Upstream errors such as a delivery
refusal use their owner's Display. The digest check uses Data's reader and
hasher in Rust. No serde adapter participates.

Every dynamic byte comparison now uses a length check and a loop.
Dynamic tests cover a different last byte, equal prefixes and unequal
lengths in both directions. Generated saves vary duplicate capability
names independently of their binary values. Both joined targets check
declarations and frame sizes. The saves code has no f32 arithmetic,
Slice[i64], arena allocation or large local stack arrays. Shape scratch
grows in the driver. Inputs include floating point bytes, but the
comparison preserves wire bits and never calculates a NaN. The shared
Events provider canonicalizes floating-point words where Rust rewrites
a pending block. There are no platform math calls.

## Ownership in the second pass

The adoption controller issues inspect, register, load, then describe
requests. A changed identity needs no describe operation. Failed loads
keep the saved identity and the precise changed flag. A schema difference
or any changed, removed, defaulted or migrated count restores the save.
K ignores visited counts, ids and field tags when classifying a save.
The driver lends typed declaration rows, two borrowed report tables
and one candidate slot. K builds Data nodes and emits the wire bytes. No Rust adoption
classifier remains. The previous build-time label table bypassed K
at run time. Every call to as_str now invokes gc_saves_label and
maps the returned bytes to a static reference without a cache. The adapter cannot keep the
const qualification. The pinned rustc rejects a call to gc_saves_label
from a const function with E0015. These limits make adoption partial.

The detached restore controller rejects a failed completion before
issuing another request. In particular it checks all capability names
before loading the first one. A typed migration uses the prior output
index selected by K after any intervening renames. K also owns direct
copy and drop rewrites. Migration now resolves resource slots with
gc_saves_slot. K Data gd_sort returns a stable order of id and index pairs.
The adapter moves each typed value in that order. The implementation
cannot recover the executable body of an arbitrary game transform
from that index. In the actual Rust
adapter the game still supplies the typed operation. It also walks
nested shape values and provides the live World and Sim payloads. The
affected source regions span 417 of 956 lines in save.rs and 409 of
914 in migration.rs. Those regions include some already ported work.
An additional 140 lines of the stock reader apply only to frames beyond
a u32 slice. The lane blocker report gives the ranges, callback examples
and const reproduction.

## Clean archive on Update 6

The full pre-change baseline used cb1d645384. I ran `./check.sh refresh`
on an archive of d7eadafb61 and committed the resulting receipt. From
an archive of 42b411ba37 I reran the default command with RUST_TREE
set to the pinned reference and CARGO_TARGET_DIR and LASER_CACHE_DIR
unset. The two receipts hashed to
`4320ab548f7bb0b9e36b040a94f6be59ad651152b26d1b6e2e5406c933f3c221`.
All 51,329 regular files matched by path and hash after each run.
The separate build without Rust produced identical source, bindings,
native archive and Wasm. The seven input tables matched Rust. Every
byte of the previous main replay remained as the prefix of the new
replay, followed by eight new tests.

## Clean archive on Update 5

The full command ran unedited from df76d39244 with fresh caches.
All 51,205 regular files matched by path and SHA-256 before and after.
The new receipt and the committed file both hashed to
`0c1b5c9aef3dec9613c167f472c8403cc1d5f35d220dd52d7bdaf2d52f267982`.
A standalone build with both Rust source variables unset reproduced
the joined source, bindings, native archive and Wasm of this full run.

## Earlier archive and count limits

The full command ran on Linux x86-64 from an extraction of
`git archive 74be6bf88` in a fresh directory. RUST_TREE selected the
disposable reference at the pin. CARGO_TARGET_DIR and LASER_CACHE_DIR
were unset, so the script allocated its own targets. The seven tables,
[diagnostics](oracle/messages.tsv), [adoption traces](oracle/adoption.tsv)
and bindings were compared in scratch. The check leaves the result
receipt there. The before and after inventories of 30,207 regular
files matched by path and SHA-256. A separate `env -u RUST_TREE -u EXACT3_BASE ./check.sh build`
produced identical joined source, Rust bindings and Wasm. I could
inspect the macOS paths but had no arm64 macOS runner here.

The original decoder formatter narrowed an offset to a wire u32. It
would have displayed offset zero at 2^32. The K formatter now handles
the full host width, and the stock oracle supplies 2^32 and usize::MAX
cases. New vectors also pin maximum version and mismatch values and the
maximum variant tag. Each runs with exact output capacity and one byte
less. Inputs outside the typed payload widths return GD_NONE. Read and
write counts go through gc_saves_fits, tested at zero, u32::MAX, its
successor and u64::MAX. Oversized saves now retain a bounded K header
and a segmented Rust read. The new [wide test](oracle/wide.rs) compares
seven valid total lengths across v3 and v5 including both sides of
2^32, as well as trailing bytes and capsule inspection. It maps sparse
memory and does not populate the allocator section. A Rust count passed
through save_count outside that range gets the original panic message.
The full writer still requires each loan, including its growing output
buffer, to fit the generated binding's u32 length. The sparse reader
test makes no claim about encoding a multi-gigabyte World.

## Update 6 ownership and comparisons

The full pre-change run on 335a4d45 reproduced the behavioral counts
and both Lean totals from Update 5. The binding hash changed. After
the baseline, each of the three unfinished files gained a K operation.

- [Capabilities](capabilities.lsrk) accepts name spans for saved and
  registered capabilities and writes the payload index for each hook.
  Missing payloads use the saved count as a sentinel. A missing hook
  returns the first unknown name before any load. The content check
  searches typed initialisers for the saved id before applying the
  digest rule. The resource slots from admission now flow into restore.
- [Migration](arrange.lsrk) accepts borrowed spans of converted values
  and shapes. A checked helper writes id and index pairs and calls
  gd_sort on each side of the column boundary. K moves the bytes,
  writes both length prefixes and emits the ordered descriptors.
  A short destination leaves no published lengths. Rust still supplies
  the typed values and their game-specific transforms.
- [Description](description.lsrk) receives the typed Shape declaration
  as preorder rows. The K helper checks parent indices and constructs
  the scratch layout for gd_shape_encode. K emits the tick rate,
  chance, content ids, argument shape and both ordered shape groups.
  The input_shapes field is excluded just as it is in descriptions_match.
  Rust adapts the recursively typed fields and holds the candidate.
  The seven lines of the const label method still need a const binding.

The [additional generator](oracle/loans.rs) uses separate streams
starting at SEED+2 through SEED+4. Each comparison ran one million
times. Binding results were 212,870 accepted and 787,130 unknown.
The content policy allowed 792,884 and rejected 207,116. These two
isolated references use Rust's iterator search and the original policy.
The public game tests also run against the integrated adapter. All
one million permutations matched Rust Data shared_sort_by_key and
Writer. All one million description byte streams matched Writer and
Shape::encode. Shape tags F32 and F64 describe types. No new parameter
is a floating-point value.

The added [mutation sample](mutation-update6.tsv) uses 335a4d45 with
40 mutations for each new file. The unchanged implementations retain
their Update 5 sample on 91ed8193. Short span arithmetic, exact capacity,
non-UTF-8 values, equal column ids and missing declaration roots needed
new tests. The final sweep refused 118 of 120 with no timeouts. The
[remaining two](mutation-survivors.tsv) affect an unreachable failure
return in gd_sort's caller and an empty tail in the shape encoder.
The two samples cover 14 implementations with 552 refusals and eight
equivalent changes in all. The declaration-only projection still has
zero candidates.

During test authoring, record slices refused take with LSR0107,
FixedArray with zero entries failed with LSR0102 and an empty record
arena lacked as_slice. The native generator supplies the empty tables.
Dedicated fixed arrays exercise the K guards without aliasing. A
positive named-operation example passed on all three arms. A stored
callback field still reports expected one typed field per line.

## Mutation study

Run `bash oracle/mutate.sh` from this directory. The script builds
[the Pilot runner](oracle/pilot.rs) with the checkout's syntax, IR and
interpreter crates. It joins each mutated copy with its fixed providers
and runs the committed replay cases. A failed parse, elaboration error,
trap or false test rejects the fault. The unmodified program also runs
through the full three-arm comparison in `./check.sh`.

The first sweep left 82 survivors, including 29 in the unchanged Data
dependency. The new [boundary tests](oracle/limits.py) distinguish
length errors from count errors, preserve the first failing section,
and cover reserved topics, held names, presses and moves. Route tests
place a cycle exactly at capacity. Data tests cover all callback phases,
full report rows, repeated records and field ownership. A few new
test expectations initially failed on the control. I corrected the
invalid block status to 2, the initial parser status to 0 and the
remaining byte required by the held count guard.

The [Update 5 sample](mutation-audit.tsv) covers all ten local implementation
files and the unmodified Data source with 40 seeds each. The two
record declarations in migration_types.lsrk gave zero candidates.
Running the script again from an archive of a566d6c09 with RUST_TREE,
EXACT3_BASE and CARGO_TARGET_DIR unset produced the same file, line,
change, classification, source and outcome for each mutation. Only
the timing column was excluded from comparison.
434 of 440 mutations were refused with no timeouts. Six have
[equivalence arguments](mutation-survivors.tsv). That file also keeps
the earlier adoption and resource-order arguments. The diagnostic comparison moved from
line 5 to line 11 when the 64-bit offset helper was added.

### Earlier samples

[The sample](mutation-sample.tsv) records independent kmutate runs during
development. The original sample covered the nine implementation files then present. The
declaration projection has no functions. Of 106 seeds, 94 were refused
on the first run, 12 survived and none timed out. Nine survivors now
have a named negative test in [seeds.py](oracle/seeds.py). The other
three have [equivalence arguments](mutation-survivors.tsv). The earlier 28
named mutants included those nine. All 35 now have failing tests with
an unchanged control. This is a sample, with no exhaustive mutation claim.

After expanding adoption, four of 40 mutations initially survived.
The added cases distinguish an unknown label with enough room to write a
known one, short second decimal output and two missing saved-identity
flags. All [40 adoption mutations](mutation-adopt.tsv) were then refused
with no timeouts. The exact command uses the same environment as below
and `kmutate adopt.lsrk --root . --run 'bash oracle/mutant.sh adopt'`.
The diagnostic harness initially lacked gd_variant_id. Using the full
base manifest fixed that dependency. The [diagnostic sample](mutation-errors.tsv)
refused 15 of 16 mutations. At the one surviving comparison an empty
tail cannot hold the first hexadecimal digit. gd_hex16 returns zero
without a write, and both branches return GD_NONE. See the [survivor
table](mutation-survivors.tsv).

To resample one source in the port environment, run from this directory
with the desired file name and budget. The driver joins against the
unchanged parent and regenerates tests from the committed tables.

```bash
export SAVES_CORE="$(cd .. && pwd -P)" PYTHONDONTWRITEBYTECODE=1
kmutate report.lsrk --root . --run 'bash oracle/mutant.sh report' --max 6
```

The samples found missing conflicting-target, legacy decoding, compact
frame, capability and diagnostic buffer cases. The refusal writer needed
a zero check for gd_decimal, whose short-buffer result differs from
gd_copy's GD_NONE. Short diagnostic prefixes are now all exercised. An
initial compact-section seed failed with `AssertionError: ('frame', ...)`
because a literal cut at byte 83 still fell inside the allocator. Recording
the writer position at the start of the actual section gives byte 84.
The mutant then traps at `slice.tail(88) out of bounds (len=84)` and
the real implementation returns the Rust refusal position.

## Integration, misses and remaining dependencies

An early rustc invocation reported `E0463: can't find crate for
exact_game_core`. Cargo supplies per-artifact dependency directories.
The harness reads the emitted artifact JSON. The tap count first missed
two is_err calls. The revised pattern asserts the complete call count.
The components macro also needs CARGO_PKG_NAME. An ad hoc debug adoption
probe initially assumed a hash suffix for libexact_game_drift.rlib and
reported an absent extern location. The correctly located library
matched all 122 rows. The integrated command uses Cargo for that example.

The first core suite reported `558 passed; 1 failed; 17 ignored` at
every_test_file_is_registered with `Bun 1.3.14 is older than the pinned
Bun 1.4.5`. The checker now selects the installed pinned Bun. A wider
adapter then failed core/tests/content.rs:370 with `header mutation 26
allocated 129 times, past the fixed bound of 128` (20 passed, 1 failed).
Short-lived parser, input and schema loans now use inline arrays with
heap fallback. Splitting off an entire resource vector transfers it.
The unchanged 10,000-mutation test measured a maximum of 124 and the
focused content binary passed all 21 cases.

A grouped edit declaration gave LSR0105 for the second output slice.
Repeating edit on each slice fixed the loan. The minimal function-valued
game hook produced LSR0005. The production plan returns step indices for
specialized dispatch. The registered games still need K implementations
of those hooks and a History owner for detached typed reconstruction,
rebuild and publication. A passed integration suite verifies the replaced
paths only. Rust retains shape traversal, typed conversion, an ordered
registry and the returned simulation. See [requests for the lead](NOTES.md).

## Combined library

On d7eadafb61 the lead joiner collected 203 sources, including
the saves group, History's Data wire helpers and the Tree index once each.
Running `laser verify joined.lsrk --lean --target=TARGET --json` on
native64 and wasm32 approved 6,860 of 12,500 sites on each. These counts
describe the whole production join. The isolated evidence uses the
smaller library. An intermediate build before the new error formatter
passed 197 three-arm tests. I stopped its redundant Cargo build after
starting the complete check on the final library.

The first version of the new controller treated Store::restore as unit.
Rust reported E0308, expected (), found u64. Discarding the revision as
the original code does fixed the adapter. A K conditional initializer
gave LSR0013 and a shared empty loan from the array under test gave
LSR1003. Separate returns and an independent empty slice resolved both.

## Adapter controls

[The entry inventory](oracle/adapter/entries) is checked against the
calls found in the three overlaid files. Of the 39 saves exports, 35
are direct calls. K calls gc_saves_adopt, gc_saves_outcome, gc_saves_name
and gc_saves_check_digest internally. Seven entries belong to shared
providers. Following calls from the overlaid files reached all 61 local
functions statically.
The bypass tests verify actual calls at the Rust boundary. The Data
migration helpers for typed phases and headers run in the standalone
replay only. The migration claim covers Data's report and ordering operations.
The generator inserts an opt-in early return in a scratch copy of each
generated binding. The production library and original bindings are
unchanged. A fresh process records the first test or trace to call each
entry. Each selected test must also pass alone. Another process skips
only that entry and returns the sentinel FFI failure before any call to
K. It must exit unsuccessfully with that sentinel. This detects a lost
call or a discarded failure. Value mutations and stock comparisons test
the meaning of the returned value separately.

A new adoption probe initially differed at byte 307 of the third line.
The debug report included `visited: 1` and the release report omitted
the debug-only field. Building both sides of that probe with the dev
profile keeps the complete report in the comparison. The main grammar
oracle still uses release for delivery semantics. The original and integrated
controllers agreed on all six candidate traces including hashes, reports,
refusal reasons and saved identities on both sides of the registration
and load gates. The earlier run compared twenty public diagnostic traces. All 25
now match on both sides. All 26 three-arm diagnostic tests passed,
including the combined invalid-input test. All 42 bypasses failed at
the selected boundary, including the run-time label and count check.
The harness also changes successful results. The unmodified registration
order test fails on swapped capability payloads, a rejected digest or
a failed migration output. Changing just the saved tick rate in the
encoded description causes a restored outcome in the public adoption
trace. Changing the bytes returned by label produces restarted.
The positive controls run first. The injected edits affect a scratch
binding only.

## Findings from the two independent audits

[The response](AUDIT-RESPONSE.md) maps each finding to its regression.
Before the new cases, M8, M5 and H all passed the old K replay. M8
changes the omitted resource byte. M5 causes an overflow at 2^32 and
H wraps to the wrong index. All three are among the 35 named faults.
The checked interpreter now rejects each one. An early-return test
could miss a successful call whose answer was discarded. The injected
logic, content and status changes now flow through the public identity
entry. A scratch copy that went back to the stock Rust decoding after
unwrapping K failed with `identity_of ignored K field` for logic.

A preliminary standalone build produced both artifacts, then the
shell reported `.lsrk: command not found` after the script was edited
during execution. The rerun on unchanged files passed. When checking
the candidate receipt I found that Cargo's compiler-message records
also identify exact_game_core. Reading a compiler profile from the
warning produced `KeyError: 'profile'`. The corrected reader checks
the compiler-artifact record for a release build without debug assertions.
For the first Q1 test I invoked a shell script as an if-condition,
suppressing errexit. The assertion appeared in its log but a later
command masked the status. Running the Python probe directly returned
exit 1 for the faulty adapter and zero for the actual adapter.

## Integrated results

The default dependent is exact-game-drift. It reloads kept saves and a
save made during a drag. Core passed 887 cases with 19 ignored. Drift
passed all 16. The adoption trace matched all 122 rows after linking the
K library. The generated overlay leaves three warnings about replaced
Rust paths, covering Hasher, hash_encode and hash_moves. All 20 assigned
Rust tests ran unmodified.

An earlier planned full exact-game-save-check run would build the Guide
desktop and audio stack. Cargo's inverse tree includes alsa-sys through
cpal and native-sound. The host probe returned `Package 'alsa', required
by 'virtual:world', not found`. I stopped that build during dependency
compilation. The extra check builds the original save-check library and
runs eleven independent Rust test files directly. All 45 tests passed.
This excludes guide.rs and is supplemental to Drift. The host lacks the
development metadata for that test's native dependency. No packages
were installed and no Guide result is claimed.

An earlier group ledger check stopped on a stale Delivery receipt before
reaching saves. After the merge, `python3 ../oracle/ledger.py --groups`
succeeds and includes saves. A separate
check matched all seven assigned paths, kinds, newline counts and K
paths to the pinned Rust tree and the lead's plan. The seven-row ledger
counts 3,250 lines. The lead's extra terminal line per file accounts
for the difference from the shared 3,257.

## Shared Store, Data and registry providers on 3214567e

The additional consumers import the lead's original records and bodies
as siblings for standalone testing. In the aggregate library the lead's
join owns those definitions once. The group check uses the lead's
internal projection of the same files. No shared definition was copied
into a new production module.

### Save, 956 source lines

A closed capability registration has a stable slot and a body number.
For a matching byte representation K creates the arena and writes
the live words by slot in name order. Empty writes disappear. Load
resolves saved names through the previous duplicate and binding checks,
then visits every current slot. K reads the bounded payload, checkpoints
the successful row and restores the same slot in a fresh arena. It
rejects a trailing write before a candidate can escape. On a payload
that falls outside the closed codec the game still supplies its typed
diagnostic. Neither a name nor byte length proves the type of the
private object. A real hook still owns its effects. The K observation
runs on a fresh tick arena after rebuilding and only with a frozen
store. Its returned tick is the tick handed to the installed hook.

For one-field integer and boolean columns the adapter lends canonical
run bytes. K splits at 64 or 512 rows, claims initialized bytes,
validates presence, stages the decoded value and installs only a
complete batch. The journal and byte page are private and get discarded
on failure. K pins a version, restores into an empty directory, drops
the previous references, reads its installed run and releases the last
reference. Store still checks allocator identity and materializes
native values. A 515-value scene crosses both page sizes and leaves a
hole. The changed-result control flips the last loaded byte from 3 to 2.

The first focused run passed 107 cases, then the content suite returned
20 passed and one failed. The failure at core/tests/content.rs:370 read
`header mutation 26 allocated 137 times, past the fixed bound of 128`.
Heap-backed shape and name projections in the adapter were the extra
work. Fixed stack loans brought the measured peak down to 127 over all
10,000 mutations. The unchanged content suite then passed 21 of 21.
The final focused build also passed all 17 selected save, evolution
and boundary cases.

### Migration, 914 source lines

The saved schema is decoded into a graph. A separate declaration carries
the current names, type names and retired tags. For flat records K maps
each saved field to its destination or skip node. The same provider
drives ordinary load, route validation, plan completion and change
checks. For flat scalar records the converter runs after the typed
steps on the private value. Changes in field order and retirement are
covered directly. An open transform, default encoder, compound shape
or a typed conversion failure still needs its game owner. The probes
inject changes in conversion and in the migration call to field planning
independently of ordinary load.

### Adoption, 137 source lines

The adapter lends the typed fields of DecodeError or a content code,
the development sentence and plain typed arguments. The immutable
notes retain the sentence, receipt, site and any scope until the reason
is copied into AdoptRefusal. Decoding the five-byte refusal code and
its arguments uses the same provider as the standalone fragment tests.
The differential driver compares all seven decode variants against
Rust Display and compares typed receipts to Refusal::write. The original
Rust error has no scope field. The adapter passes the inspect or load
site and an empty scope. Nested content, offsets beyond u32 and the
private development sentence still need their host owner. The const
as_str limitation remains.

### Mutation sample

Only the five new K files were swept. The sample in mutation-detached.tsv
has 200 edits, 190 refused, ten explained and no timeout. The earlier
sample in mutation-shared.tsv still covers staging. The new survivors
cover private journal cleanup, page invariants, redundant graph guards
and the flat caller domain. Each is recorded in mutation-survivors.tsv.
A first sweep launch while the new graph source was absent failed its
unchanged-copy check and seeded nothing. It was repeated with the full
manifest. All checks use the same pinned compiler.

### Archive verification

The refresh of 1fb16d50c7 checked native64 and wasm32 with 2,741 of
4,984 Lean sites approved on each. The combined Core join had 279
sources and 8,888 approvals of 16,152 on each target. The two builds
with and without Rust paths produced byte-identical K, static library,
bindings and Wasm. All 68,734 file hashes of the refresh archive
matched after the run. The [receipt](evidence.json) records the tool
hashes and all individual input and result counts.

The new adapter controls detected changed capability framing, restored
word, boundary tick, installed scalar byte, wire plan, typed value,
converted row and adoption sentence. Migration separately refused both
a skipped and a replaced registration result and both faults in the
evolution call. The full run detected all 59 skipped entries, all 22
result substitutions, the four migration controls and all three header
field edits. All 52 named K faults failed a designated test.

The default check on a clean archive of 53bb2ac384 ran with fresh
target and compiler caches. The receipt matched byte for byte and all
68,735 archived regular file hashes remained unchanged. Both ledger
modes agreed on ownership and status for all seven rows. The group's
newline count is 3,250 and the assignment inventory counts 3,257.

## December 16 published save providers

The group join uses the lead's original definitions and the content
slices from the lead's maker and seal generators. Integrated Core already
owns those dependencies. The group adds only its own sources to that join.

### Frame and registered values

[Catalog](catalog.lsrk) admits one pinned frame, constructs its typed
directory, finds the registered content slots and reads each compact
section independently. The adapter retries a short directory with the
returned count. Inspect validates the pending section before publishing
the directory. Events supplies the decoded contact fields. The shared
anchor writer emits primary and held rows, including the empty primary
prefix on a slots-only tail. The scalar column journal obtains the
page layout from the same kind registration as the shared provider.

[Roots](roots.lsrk) stages the three registered bodies, releases the
source claim before encoding the clone and checks that every successful
operation empties the private pool. The game still owns its typed
object. A supplied Blob uses the matching immutable bytes only after
the existing resolver and budget checks succeed. The capture remains
readable after releasing the live claim. The closed tests pass setup
and current arguments separately to the computed maker. A registration
closure has no extractor for the constant fill, so a live computed
maker still runs through the game. A save body above half the slice
range retains the original writer because two copies cannot share
the same byte arena.

A first integration run requested a resource shape before checking
for a supplied source. The stock content mutation test reported
“header mutation 56 allocated 129 times, past the fixed bound of 128”.
Moving the request after those gates restored the original bound.
All 10,000 mutations passed, with no edits to the tests.

### Routes and adoption

[Continuation](continuation.lsrk) consumes the registration, flattened
identity pairs and header. It distinguishes ordinary, reported and
work-only loads. A path with zero steps still changes identity. The
prepared reply selects the outgoing identity including the seeded fault.
The registration supplies the resource key. A 128-word declaration
buffer failed the first graph test. The three closed shape declarations
fit in 256 words, with the original 19-byte maximum output. Tests cover
each key, an unknown key and short output names.

[Candidate](candidate.lsrk) uses the parsed identity returned alongside
the inspected header through success and refusal. The generator runs
the original Sim::adopt_save for a game with no routes against a
million frames varying both identity halves, tick rate and truncation.
It checks outcome, known identity and change flag. The fixed transcripts
also cover changed descriptions, continued games and report deltas.
The registration fixture checks all three concrete resource bodies and
a live primary contact. Each of five individual output substitutions
changes its matching stock transcript. The paired game independently
checks the selection error and both directory consumers.

The remaining host ownership and requested interfaces are in
[the lead notes](NOTES.md). None of the three source rows meets the
ownership requirements for complete.

### Published provider mutation coverage

The changed sample contains 40 mutations each in catalog, roots and
columns, 22 in continuation and seven in candidate. All available
mutations were tried where there were fewer than 40. An earlier pass
exposed missing cases for adjacent column runs, failed inspections and
multiple contacts. Those vectors now exercise the affected operations.
All 40 catalog faults and all seven candidate faults failed the check.
Four column cleanup and page invariants, the two root invariants and
four graph scratch sizes survived. Their bounds are recorded in the
equivalence table. The first graph declaration uses at most 164 words
and 47 name and type bytes. The column sample now uses the standalone
import stage after fast replay. No unchanged file was swept again.

The five older sample fingerprints still verify with their original
inputs. The verifier skips the superseded column rows only after it
finds the complete newer sample. A scratch check altered the hash input
for twelve files individually, covering shared K and generator inputs,
the join, local K, fixed vectors, scripts, both affected samples and
the explanation table. Each change failed verification.

The named fault generator originally found the same pending clause in
two functions. A preflight identified both sites before the first
archive reached its fault stage. The run was stopped and two explicit
targets now exercise the two consumers independently. The repeated
run refused all 53 named edits including both of these faults.

### Verification from a clean archive

The refresh ran on 85174a0da6 and the default check on 2c9ce70095.
Both compared all 76,836 regular files before and after the run. The
default check started with new Cargo and Laser caches. The committed
receipt, generated source, bindings, native archive and Wasm all
matched byte for byte. The independent build with RUST_TREE and
EXACT3_BASE unset produced the same four build outputs. The joined
314-source library passed Lean verification on both targets with
9,535 of 17,263 sites approved. The group alone approved 2,901 of
5,259 per target. The remaining sites retain dynamic checks.

The [report](REPORT.md) records each suite count. All 20 assigned
tests ran unchanged. The status and K paths matched both group
ledger modes for seven files. No source was promoted to complete.

## December 16 segmented reads, preparation and transfer

The five production files in this round consume ten shared interfaces.
The [lead requests](NOTES.md) distinguish the closed operations from
the open game callbacks still needed by the adapter.

### Frame size and state

[Stream](stream.lsrk) passes the cursor its original u64 offset and
two adjacent loans. A section body fits in u32 bytes. Together with
its four-byte prefix it can require four more bytes than a single
loan. The host keeps the original allocation pinned. K decides how
much to consume and whether a refusal belongs at the prefix or the
end of the input. The writer emits a column prefix separately from
its body. Large writes still need a segmented sink and wide entry
metadata still uses the host reader.

The pending directory borrows the actual payload boundaries. Its
first pass can return the necessary capacity and a second pass lends
ticks and offsets for the argument events. The live Pending owner
still performs the private typed install. [Claims](claims.lsrk)
binds the capability state loan to its declared slot and list and
retains a prepared table for supplied Blob content and pending edits.
The resolver runs before that projection. The closed table cannot
recover arbitrary game callbacks or their diagnostic text.

### Registered operations

[Registration](register.lsrk) stores ordered source pairs, appends
empty and nonempty spans and retains the first invalid pair while
listing all declarations. The adapter lends a contiguous array of
opaque operations. [Preparation](prepared.lsrk) accepts only concrete
descriptors. The public Rust Migration interface exposes an Rc
callback indirectly through rewrite. Two callbacks with identical
source and destination schemas can disagree on every row. The
adapter therefore uses closed scalar plans without opaque operations
and leaves custom calls with their registered game.

[The handoff fixture](oracle/handoff.rs) drives an empty continuation
with a current and queued argument. The checks compare reported and
adopted identities and hashes with stock Rust, then perturb each of
the three preparation answers independently. The independent generator
also compares declared widening and checked narrowing against actual
Rust Migration::rewrite with exact, truncated and trailing input. Of
one million inputs, 524,343 succeeded and 475,657 were refused.

### Detached simulation

[Transfer](transfer.lsrk) uses gc_adopt_start and gc_adopt_register
after successful admission. The adapter lends the live clock, identity
and a private one-based ticket. gc_adopt_load retains a report only
for restoration. After gc_adopt_take, gc_adopt_change copies out the
six-word records and five-word fields. Only the returned ticket selects
the live object. The adapter reconstructs the public report from the
returned rows. Replacing the first returned record id changes exactly
one of the six adoption traces. The refusal path preserves the
inspection or load site. A changed identity still bypasses describe.

The provider tests run against the original listing, description and
adoption fixtures. Their authoring metadata cannot be recovered from
sim::types::Description. A saved column exposes a stable id and Shape
but no listing path, tool role or probe function. The save comparison
continues to use canonical ordered wire shapes and excludes tool data.

### Mutation review

The [five samples](mutation-loans.tsv) have 191 mutations, 181 refusals,
ten [equivalences](mutation-survivors.tsv) and no timeouts. Initial
survivors led to tests for short prefixes, malformed argument batches,
unchanged destinations, duplicate content, exact range capacity,
invalid path selection and a path with no continued identity. Each
affected file was sampled again. The isolated test selector preserves
the reachable declarations verbatim. Full parity uses the whole join.
The [manifest](mutation-inputs.json) retains earlier sample inputs and
checks 1,196 active edits across 32 files.
