# Game data experiment

[observed] First slice, gd_hex16. A dynamic table index left one Lean
bounds check ("slice.at: could not prove `0 <= idx` and `idx + 1 <= digits.len`").
Computing ASCII directly certified one of one. An inlined temporary
as_slice().eq_at held a read loan across a later write (LSR1003).
Calling eq_at directly on the fixed array worked. The test passed on all
three native arms and Wasm and refused a one-unit digit bias. The oracle
compared 4,225 numbers, a short destination and a canary. The default
system archiver rejected rcsD ("ar: illegal option -- D"). The harness
links the emitted C object directly. Explicit Wasm export of an unprefixed
test failed ("symbol exported via --export not found: test_gd_hex16").
ABI exports use the laser_ prefix.

[observed] Text and streaming hash. Adapted examples/game/digest.lsrk
and its partition and overflow tests. Nine three-arm tests also ran
on Wasm. Eighteen oracle tests include all 13 text cases, 300 other-key
SipHash comparisons and intermediate states. Production Lean approved
76/91 on each target. Names and length prefixes are runtime values.
Joined K source avoids a foreign call between rounds. Stack arrays
and caller-provided bounded destinations avoid retaining loans.

[observed] Reader, writer and lists. Twelve tests passed on each target,
20 differential tests passed including 100,000 random and edge float pairs,
integer payloads, UTF-8 and list truncations. Lean approved 114/143. The
first Wasm suite failed certification (290/341, gd_compare_list cutpoint).
Binding x.tag before using it as a loop endpoint fixed it, with the same
assertions. Reader position survives refusal. Length and count errors
distinguish the reason even for the same prefix. Caller releases the buffer.

[observed] Fixed storage and refusal. 16 three-arm and Wasm tests, 22
oracle tests, 177/222 sites on each target. Ten thousand seeded triples
per float width check clamps, including invalid bounds as codes. Eight
delivery payloads matched Refusal::write. Generation and reference counts
live in K slots. Clients must release them explicitly. Marker and listing
checks use K metadata instead of expanding a Rust macro. The compiler
accepted an unknown panic_any in a probe, producing zero. No code relies
on that behavior. See the lane BLOCKERS.md for reproducers.

[observed] Index. 19 native and Wasm tests, four new differential groups.
Lean 266/487. The K AVL uses parent links, six u64s per available slot,
with logical allocation from a free list and one descent per lookup.
The large oracle checks 448,000 keys and all 106,000 mixed operations
plus two 160-operation repeats. Fixed-width decimal string order and
owner enum order use scalar representatives. These trials have no
destructible elements, arbitrary comparator or panic unwinding. The
host supplies physical capacity. A slot write and rotations cost K moves,
so absolute Vec reallocation counters are not comparable. Merge publishes
a fresh header only on success, with bounds into the original source.

[observed] After the rule change, merged origin/port/exact3 at ede7efbc,
read the updated PORTING and compiler pin. No numbered base snapshot
or compiler update was published then. Moved shared declarations into
types.lsrk. The vector writer links debug Rust and the actual core derives.
Cargo uses debug/build/*/*/out here, so -L debug/deps alone failed with
E0463 for exact_game_core. The harness includes both search paths.
Case extraction works on scratch copies and the stock crate is unchanged.

[observed] Migration work. The four vectors include both sizes, both
algorithms, each ordered field and exact work. Three-arm replay passed
44 tests in 24.37 seconds. Wasm with default stack failed with
`RuntimeError: memory access out of bounds` in wasm-function[136].
The replay allocates 188,416 bytes of fixed workspace. An explicit
1 MiB link stack passes the same vectors. Header-only drops and renames
are distinct from the typed callback, which still needs a caller.

[observed] Shape tables store eight words per node in preorder. A variant
payload is a synthetic row excluded from nesting depth. Both parsing and
skipping use explicit stacks. 264 schema and seven skip vectors passed on
all three arms, including duplicate fields at each requested depth,
64/65 nesting, zero-width item work and early short-input refusal.
The sibling lookup is linear. Large schemas with many distinct tags can
therefore cost quadratic work compared to the reference tag index.

[observed] Record planning. Rust writes current field defaults beside
the shape because saved schemas omit defaults. The 19 slot vectors check
the actual gauge and holder fixtures, missing and ignored fields, no
finish, saved order and nested declarations with their own sentinel.
K uses explicit frames, rewinds saved positions, and counts byte reads.
The decode-to-skip fault reproduces eight reads at depth three and the
1,001st refused read at depth 24. The explicit stacks are bounded.
An unmodified Rust test remains responsible for tracking Rust allocations.

[observed] Integrated subset. Generated bindings are a separate rlib
to keep the original crate's unsafe ban in force. The first overlay
failed at store with E0463 for exact_game_data. Adding the rlib
dependency search path fixed transitive resolution. All source edits
are in a scratch clone. The original const Sip code is private to
variant_id for static tables. Only the runtime Sip, text functions,
fixed string constructor, numeric field operations and clamps cross
to K. The remaining Rust bodies are live. This is not crate-wide rung 3.

[observed] Merged the compiler update at d2a2d276. Pin dc92ac9b
imports integer-only record declarations. The shared definitions
already occur once, and the calls that cross these sources still pass
records (LSR0203 on the smallest two-consumer probe). GDTree also
includes booleans. The join remains necessary. Base 001 now provides
UTF-8 validation and search. Deleted the local implementations. The
vendored text file is byte-for-byte unchanged. The build joins its
prefix through base_validate, omitting unused Unicode case tables
after a verification probe spent over four minutes on the full module.
Hosted vector storage cannot replace a Wasm buffer. Number formatting,
AVL storage, stable sorting and explicit reference slots remain local.

[observed] Added 25 Rust vectors for inline flags, refusal delivery,
fixed storage, rewrite, and merge observations. Five pages passed on
all three native arms. Seeded controls replay a small deterministic
selection of these and the earlier schema, cursor and count cases.

[observed] Ran ./check.sh bench once at dc92ac9b on Darwin arm64.
digest-16MiB starts timing after allocation and initialization and
includes the entry call. Rust and K both produced 6f75c818f992c56b.

| First | Rust ns | K ns |
|---|---:|---:|
| Rust | 3630750 | 3806500 |
| K | 3385042 | 3556792 |
| Rust | 3463667 | 3552291 |

The combined process peaked at 18,792,448 resident bytes by Darwin
time -l. No per-arm memory attribution. K took longer on each pair.
One shared-host run of a fixed stream is weak evidence for whole-crate
performance. No timing gate or tuning followed.

[observed] The first full run after the pin change passed 55/55 on
the three native arms and approved 488/963 sites per target. Then
`wasm-ld: error: undefined symbol: __multi3` stopped the build. Isolated
to the u64 overflow guard against MAX / width. Multiplying the u32
count by the two halves of the width and checking the carry fixed
the link. The unchanged suite ran 55/55 on Wasm. BLOCKERS.md holds
the reproducer. Another 19 Rust records cover error Display strings,
repeated plan coherence and byte boundaries including short inputs.
K returns the field ends into borrowed input, avoiding copies. The
wire pool uses caller-interned skip identities and compares full plans.

[observed] Added conversion, location and filled-hole traversal. The
36 Rust inputs compare all reported placements including the current
shape, encounter index, input end, output position, steps and partial
output. K visits sorted hole ranges with two binary searches. A reorder
uses four u32 words per destination node plus temporary u32 storage
for the record bytes and placements. This is more scratch than the
reference uses for bytes. Initial three-arm equality passed but Lean
rejected the cutpoints of gd_replay_convert. Splitting hole unpacking
and placement checks out of that test driver passed a Wasm Lean build.

[observed] Shape::render, path_names and first_difference share an
iterative walker. 32 inputs include named and unnamed fields, arrays,
an enum payload, option mismatches, every integer width, string escapes
and an exhausted hollow budget. All passed on three arms and the test
module certified. Code 9 stops formatting for float Debug and string
characters outside printable ASCII and the explicitly escaped controls.
The declaration sidecar accepts UTF-8 names. A sign-bit shift combining
a u64 literal and inline u32 multiplication raised LSR0105. Giving the
shift its own u32 binding cleared it. gd_decode now certifies no_alloc.

## Earlier evidence at 401cba5c

[observed] On the Exact3 pin fa6a2bcc the fixture harvester links
the original data crate and core derives. It instruments scratch copies
to observe private inputs. It captures the loose reader's actual
position on both exits. The vector writer uses the original declaration
default encoders. K knows their canonical bytes, not the function
values. Synthetic schema and conversion cases add truncations, capacity
changes, missing paths, reordered fields and zero-width counts. Every
emitted family needs a replay function or generation fails. The three
previously restated test files keep their original controls.

[observed] The Rust index tests use arbitrary ordered and destructible
types, 32-byte alignment, panic recovery and seeded allocation and
cost faults. Three-arm records cover a bounded scalar mutation trace
and merge observations. The native comparison exercises the much
larger operation streams. It uses order-preserving scalar representatives.
The file stays partial. No exact claim about Rust layouts, destructor
ordering, allocator movement, generic iterators or panic safety follows.

[observed] The overlay is deliberately incomplete. It uses fresh
scratch targets and compares the data test directory and dependent
source tree with their originals. The selected runtime methods
exercise real consumers. The remaining Rust bodies still take part in
those runs. No row claims integrated replacement of its whole API.
The source rows describe only the behaviors named in the ledger.
The shape checker accepts caller-provided metadata. Handwritten
Data implementations and typed migration closures still need a
language-level interface. Malformed internal arenas, arbitrary
nested plans and untested combinations of faults and reordering remain
outside this evidence.

[observed] Clean ./check.sh passed on dc92ac9b. Both production
targets certified 727 of 1,483 sites, leaving 756 runtime checks per
target. All 5,318 records in 24 families replayed. The combined suite
passed 62/62 on optimized native, forced-check ASan/UBSan, Pilot
and Wasm. Another 26 direct ABI comparisons passed. All 55 independent
edits caused test failures. The original Rust data suite passed 55.
The selective adapter passed 55 data and 88 dependent input tests.
Repository checks passed including 22 caps regression tests. The
evidence at 401cba5c records this run. Rung 2 applies only to the
implemented portions on partial rows.

## Audit after merging c1d03708

[observed] The nonliteral eq_at bug affected one production marker
comparison and 15 comparisons in tests and replay. These now use a
bounds-checked byte loop. Previous green results alone could miss a
same-length corruption. Seventeen Rust marker cases flip each byte
independently and include the original. Fourteen corrupted output
records and an incorrect same-length replacement must fail comparison.
The first rerun passed 78/78 on all three arms. The joined-source check
rejects nonliteral needles, unknown callees, duplicate declarations,
signed 64-bit slices, arenas and f32 arithmetic. Initial audit counted
367,080 bytes even summing all local arrays across the suite. We link
a 1 MiB Wasm stack and enforce a 512 KiB aggregate array budget.
The large arrays are replay workspaces. K builds independently from
the reference with ./check.sh build. The check runner uses the
environment and generates the overlay under the supplied Cargo target.

[observed] Migration now requests decode, transform and encode in
order, short-circuiting on a refusal or a removed row. The callback
itself is application code. The Rust bridge exposes the requested
types and invokes that supplied function. It marshals LoadReport
vectors on every call, so repeated single-field edits pay for a full
copy in the adapter. The K representation reuses its storage. Eight
new typed, defaults and record trace vectors passed on all three arms
and Wasm. The scratch overlay removed the old migration bodies and
passed 55 data and 88 input tests. The original work tests remain
included verbatim. The final rerun is recorded below.

[observed] Slots now uses a callback interface for caller-defined
types. K selects active slots and retired skips, refuses absent
required fields, and determines which default or read to request.
The bridge marshals up to 64 descriptors on the stack and lends
larger buffers on demand. K decides iteration, selection and seek
positions. The original nested allocation tests passed with the
original Rust planner removed. All 32 plan cases plus both loose
fixtures passed on the three native arms and Wasm. The programmatic
gd_decode entry for two schema buffers remains useful separately.

[observed] Added reader spans, bounds, length, count, blob, section
and finish dispatch and routed error display, wire plan storage,
raw appends and section fixups through generated K bindings. The
56 boundary records and eight error/plan records passed in four
three-arm and Wasm pages. The Rust adapter still needs const FNV and
static schema hashing for downstream generated const definitions.
Runtime K uses the same fixed-width algorithms. The adapter interns
typed skip-shape handles before submitting wire plans.

[observed] Snapshot 002 provides integer digits. The build now selects
the unchanged formatter and its prerequisites from the vendored
number file. The 4,225 number vectors and five growing-list boundary
records passed all three arms and Wasm. Growth requests include the
post-item progress check even for the last item. The byte list prefix
can consume part of an enclosing input without requiring end of file.

[observed] The diagnostic walker now uses the snapshot 002 shortest
decimal interval with Rust Debug exponent thresholds and signed
zero handling. A committed run table selects Unicode escapes. The
offline generator in oracle/unicode.rs is provenance only. It reads
the toolchain's string escaping behavior once. The build has no
Rust source dependency. The expanded 64 view records and six planned
variant cases passed the three arms and Wasm. The overlay now maps
Rust shape objects to node buffers and back. K handles encoding,
decoding, minimum widths, skips and wire selection. Rust const ids
and PRINTS still require the compile-time language surface.

## Earlier workaround pass

[observed] The description sidecar uses tagged records with child
indices. Five Rust metadata variants and a private duplicate-role test
exercise the concrete representation. A declaration check at runtime
cannot enforce trait coherence in downstream Rust. Fixed sequences
now ask K for the next length and slot before a write. An eight-step
trace covers an empty pop, full append, reuse and clear. Five skip
records cover truncated, valid and excessive counts. Explicit
generational shared slots still require the owner to release handles.

[observed] The refusal sink now requests a marker, scalar bytes,
length or borrowed range. The 23 stop positions include the first
failed callback and a fully accepted nested receipt. Seven real panic
texts agree with K, including invalid float bounds. A private test
exercises denied locking, exact fill, overflow, unlock and the final
trap request. The delivery host remains responsible for locking and
actual panic publication. The native debug integration does not
execute the immediate-abort configuration.

[observed] A sorting continuation holds two cursors and original
indices across a user comparison. It constructs an inverse permutation
and yields swaps without holding a loan across calls. The harvester
records both original sort laws with their reversed-tie faults.
Twenty-four additional rows cover lengths 0 to 64 with repeated keys.
The generic map still needs payload destruction on unwind. The
large mixed streams remain native-only evidence. Allocation and
debug cost models for arbitrary Rust maps have no whole-file claim.

[observed] Preflight caught a duplicate gd_order during the sort
work. The new controller is gd_sort_step. A mutable take lost its
edit mode (LSR0105 and LSR1003), so the controller takes the whole
workspace and explicit count. The sequence driver first reported
`error: wasm32 Lean certify gate failed (1178/2512 sites Lean-certified)`.
A separate contents check kept all assertions. The sort replay then
reported the same gate at 1240/2626 and 1240/2627. Using a fuelled
loop and binding a fresh completion before updating the cursor restored
the cutpoint. Verify each joined suite as well as the production unit.
The native record-import update cannot remove the join. The calls
between modules pass whole records, and GDTree includes a bool.

[observed] The full runner passed on dc92ac9b and fa6a2bcc. The
5,543 records span 38 families. There were 94 passing tests on each
of optimized native, forced-check ASan/UBSan, Pilot and Wasm. Local
arrays summed to 373,510 bytes in the test join. Both production
targets passed Lean certification with 948 approved of 1,834 sites
and 886 residual checks. The K-only build succeeded with RUST_TREE
unset. The extra ABI suite passed 26 tests. Each of 80 independent
mutations caused an actual test failure. Mutants run all callers
reachable from the relevant compact replay or private test roots.
The mutation sample cannot establish coverage of every possible edit.

[observed] Stock data passed 55. The runtime overlay passed 55 data
and 88 dependent input tests. The overlay emits one dead-code warning
for Reader::evolves after replacing the cursor. Migration and slots
now run through K with the caller's supplied codecs and functions.
The integrated rows include those two sources, three complete K test
files and five replayed test files. The other seven sources and one
test file retain rung 2 for the behaviors described in coverage.csv.
The absence of an independent review leaves rung 4 unclaimed.

## Audit of the portable runner and runtime calls

[observed] The initial rerun on compiler update 4 and Rust 1.100.1
passed all 94 native and Wasm tests. The shared environment then
moved to update 5. The final evidence records the compiler pin
from the environment and the toolchain from rustc at run time.
The flat-record import and the Wasm high product probes both passed.
Unknown panic_any now gives LSR0102. The join keeps the internal
functions private. There is no floating-point arithmetic on an
untyped literal. Numeric NaNs in the native clamp comparison use
class equality, and serialization checks the actual bytes.

[observed] The portable check resolves libraries from the Cargo JSON
stream. A scratch directory holds every generated file including
evidence. A source archive built both K targets with RUST_TREE unset.
The K source was byte-identical in the comparison. The build checks
the three vendored files against base 006, without refreshing them
in place. Rust Debug escaping is regenerated for every Unicode scalar
in scratch during the full comparison. These runs used macOS arm64.
Linux x86-64 remains an untested host here.

[observed] The million-case native comparison mixes generated schemas
and malformed bytes, including all possible first tag bytes, truncated
counts, control bytes and invalid UTF-8. Primitive operations run for
every case. Value operations rotate among eight types. Each case
compares all three conversion modes with matching old and new
schemas and no holes. Fixed vectors supply reorders, hole placement,
defaults, retirement and other cross-schema behavior. This sampling
does not cover all combinations of input and declaration.

[observed] The first bypass probe missed gd_variant_id. Adding a
retired enum tag made its failure visible. The client now checks
the output of an unchanged Rust program twice, then refuses each
early return in the generated adapter bindings. Removing a binding
from the overlay also fails the required symbol check. The adapter
still warns about a dead Reader::evolves method. Neither test tree
is edited. Generic payload cleanup and typed panic publication still
run on the host. There are no serde-derived parsers in the adapter.

[observed] The first archive reached the ABI tests, then failed with
"original-probe ... returned non-zero exit status 101". The new probe
had tried to downcast the debug clamp panic to a delivery Refusal.
This profile reports a String. The stock length panic also ended
in TryFromIntError(PosOverflow). The adapter now obtains that detail
from the host conversion error after K refuses the length. The
comparison includes the whole panic string and full-width diagnostic
offsets and lengths, even above the wire limit.

[observed] A fixed skip workspace sufficed for decoded schemas.
Callers can supply deeper declarations. Both skip and field spans
now borrow storage sized from the declaration. Passing a declaration
through the schema decoder also incorrectly imposed its duplicate
tag check. The bridge passes the nodes directly to K. The client
compares a repeated field tag and 100 nested arrays, and asks repeat
for usize::MAX items with a callback that fails on the first. The
repeat controller now takes u64 counts. The K tests cover a short
workspace, an exact fit, and zero work for an absent option.

[observed] The first kmutate campaign crossed the compiler change.
It sampled up to twelve sites per unit with seed 1. Of sixteen
production units, types and escape had no sites. Of 168 trials,
133 were refused, 33 survived and two timed out. The timed-out
edits removed progress in the sort or conversion driver. Both
drivers now guard progress separately. Six equivalent edits are
explained in mutation-survivors.tsv. The remaining 27 survivors
and both timeouts became permanent fault controls. The runner
requires a named failing test for each of them. A timeout, a
compilation error or a failure to locate the edit fails the check.

[observed] After changing traversal storage, kmutate sampled another
12 sites in shape and 12 in wire. All 12 wire edits and 11 shape
edits were refused. Changing the disjunction in gd_measure to a
conjunction survived. A four-word header and a subtree end one word
past the supplied buffer exercise each side of that guard. The new
edit joins the permanent controls. This is a sample, not a guarantee
about other edits.

[observed] The final source archive on 91ed8193 and fa6a2bcc passed
110 tests on optimized native, ASan/UBSan, Pilot and Wasm. The
5,543 Rust records cover 38 families and the extra ABI suite passed
27 cases. Lean approved 951 sites with 890 residual runtime checks
on each target. All 110 permanent edits failed real tests. Stock
data passed 55, overlay data passed 55 and dependent input passed
88. All 54 bypasses failed the client. The eight integrated test
files have status replayed. The earlier designations of three as
complete and the line totals that counted an extra line per file
are superseded. See coverage.csv for the eight partial files.

## Audit response on update 6 (335a4d45)

[observed] The audit at 7ed7c602 (compiler 91ed8193) found no wrong
answer in the two complete rows. It did find three accepted mutants
(M5, M9, M13), an adapter fault the check could not see (F12) and a
trap above 4 GiB. Each now has a test or control. See
AUDIT-RESPONSE.md. The check gained a spoil control that perturbs
each K answer after K computes it. On its first run it found that
nothing in the probe consumed `gd_variant_id`.

[observed] F4. Reader positions are u64 in K (`gd_advance`, slot and
cursor positions). `oracle/adapter/wide.rs` runs a zeroed 2^32+8
byte input through `step`, `rewrite` and `Cursor` at four positions
around 2^32. The original crate and the overlay print the same 15
lines. A reader call that lends more than `u32::MAX` bytes to K is
refused with `TooLong`. Rust answers those calls, so this is a stated
limit, not parity.

[observed] Generated evolution vectors (512 old and new shape pairs
from a seeded generator, with retired tags, planned flags and
per-record plans) found three wrong answers in `gd_evolved`: the
Reshaped owner under a container, plan refusals reported after a
later field error, and retired tags scoped by type id. Conversion
cases found a fourth, partial output after a failure inside a
reordered record. All four were fixed in K and are pinned by vectors.
The fixed vectors had not reached any of these.

[observed] kmutate, seed 7, 40 mutants per file over 14 files: 560
seeded, 435 refused, 2 hung, 123 survived. 88 survivors are now
refused by new vectors or K tests. 32 are equivalent, each with a
reason in mutation-survivors.tsv. 2 sat on rewritten lines, and one
loops where Rust refuses. The survivors clustered in three shapes:
- a status check after a call whose error a later check returns
  anyway (equivalent);
- a status check whose removal lets a later field overwrite the
  first refusal (killed by "fails, then fails differently" vectors);
- a boundary in a loop that only wastes work (equivalent).
The second shape was the most common gap. Fixed vectors seldom put a
readable or differently failing field after a failing one.

[observed] Tooling friction. My replay script matched kmutate's
`was` text by substring, so `<` also hit the `<` inside `<=`, and the
`(removed)` notation was pasted literally. Both produced mutants that
did not compile, which the replay counted as refused. The check's
mutation stage requires a `test_gd_` failure and rejected both
pairs. The script now respects token boundaries and deletions. The
true mutants were rerun and are refused. Mutants refused only by a
full-replay vector need that vector in the control subset or a K
test, because the stage replays only the subset.

[observed] Full check on 335a4d45, macOS arm64: passed. Stock 55.
Vectors 6,169 in 41 families, sha256 3afdc3d0. K suite 167 on three
native arms and 167 on wasm32. Lean approves 943 of 1,877 sites on
each target, against 951 of 1,841 on 91ed8193. The new code adds
sites, and update 6 notes that counts move. Differential 27, with
1,000,000 generated cases. Mutants refused 249, of which 167 are
regressions. Adapter rung: 55 data tests, 88 dependent tests, 55
bypass and 55 spoil refusals, 15 wide cases equal.

[observed] digest-16MiB on 335a4d45, paired ns (Rust, K):
(3822375, 3968417), K first (4842959, 4890417), (10090750, 3943666).
Peak RSS 18,808,832. K was slower in two pairs, and one Rust sample
is an outlier on a loaded shared host. The result is inconclusive.
This is a baseline record only, with no optimization pass.

[inferred] Update 6 does not raise any partial row. The remainders
are typed payload ownership, open trait constraints, const evaluation
and typed panic. The new shared records are fixed-width and
non-generic, and a function parameter has a known set of bodies. The
index comparator is a Rust closure over a caller type, so the
request protocol stays. See BLOCKERS.md.

[observed] Moved `Shape::path_names` into the overlay. The adapter
marshals the declaration with the existing node layout and a preorder
name stream. Writing the probe case showed that `gd_path_names`
unwrapped at most 65 nested Options. Rust's loop is unbounded, and a
declaration in memory may be deeper than the wire limit of 64. The
bound is now the node count. A K test with 70 Options fails on the
old bound and passes now. The probe prints six paths on both builds,
the same. render and first_difference stay in Rust: the K walker
keeps 66 frames in a fixed array, and moving them needs a
caller-lent stack. The check then passed again: 168 K tests per
target, Lean 944 of 1,878, 56 bypass and 56 spoil refusals.

[observed] Re-sweep of the edited files. kmutate seed 11 on slots,
convert and view and seed 13 on convert, 30 each, and hand-written
mutants of `gd_plan_order`, `gd_unmark` and the rollback. Survivors
led to the following:
- K tests for every workspace refusal on the direct ABI (placement,
  reorder, evolution mapping and plan order), at the exact size and
  one word short.
- View vectors at the hollow budget. Only Arrays reach it, because a
  Seq count is checked against the bytes first.
- Clamp messages with fractional and exponent bounds. The message
  replay now reads its inputs from the vector, where it had hard-coded
  them.
- A dropped enum variant in conversion.
- A `dupconvert` family for declarations that repeat a tag.

The last showed that K disagreed with Rust in every mode on such
declarations. It also showed that my earlier rollback erased output
that Rust keeps after a missing default during write-out. Both are
fixed. The control subset of the replay had silently shifted when I
inserted view cases, because the float diagnostics shared the family
and were selected by index. They are now the `debugview` family.
Friction worth noting: selecting controls by index inside a growing
family is fragile, and a per-family name or a tag in the vector
avoids it.

[observed] Full check after the re-sweep on 335a4d45: passed. Vectors
6,195 in 43 families. K suite 175 on three native arms and on
wasm32. Lean 948 of 1,893 on each target. Mutants refused 281, of
which 199 are regressions. Rung 3 unchanged: 55 data, 88 dependent,
56 bypass, 56 spoil, 15 wide cases equal.

## Shared interfaces for game/core (STEER, 2026-12-15)

[observed] game/core's NEEDS.md lists three game/data entries:
Shape / About / Wire (4,768 lines waiting), Data::encode / decode
(4,230) and Fragment / DecodeError (1,526). Each is now published as
a K module under shared/ with an importing client. EXPORTS.md gives
the files to vendor and the contracts, and SEAMS.tsv lists the state.
Core vendors the crate's `gd_` files and joins them into one
translation unit. The shared modules are therefore generated:
shared/vendor.py appends private copies of every crate declaration
the hand-written API reaches. On update 6, private functions, records
and constants may repeat a name in another module, and only public
names must be unique across the graph. A prototype confirmed this,
and the shared replay suite confirms it on every check by joining the
whole crate beside the imports.

[observed] Authoring friction on 335a4d45:
- An Arena gives a slice view only for `u8`. The graph therefore
  keeps nodes in the caller's `u64` slice, with a small record of used
  prefixes and a request-and-retry contract, which matches
  kernel/style's comparison pool.
- An import must name a sibling file, so the check copies the modules
  beside the suite.
- An unused import is an error, while a record that an imported
  function's signature names must still be imported. The replay
  generator derives both sets.
- Empty array literals are not accepted as arguments. Tests pass a
  named FixedArray, taking zero elements.
- Loops that fill a local FixedArray inside a large replay function
  failed the Lean cutpoint check. The same loops in a helper over an
  edit slice pass.
- Rust's `Vec<T>::shape()` debug-asserts that an item takes at least
  one byte. Rust therefore cannot encode a growing list of empty
  records, and no vector can show its typed-decode refusal. A K test
  covers that path on a decoded shape. The declare call accepts such
  shapes, as Rust's Shape data does.

[observed] Evidence. A new family records Rust `==` on 24 declared
shapes, each differing from a base in one part, in all 576 ordered
pairs. The parts include record, enum, field and variant names, ids,
tags, kinds, lengths and order, and the ignored capacities, defaults,
retired tags and planned flags. A family of 565 typed decodes uses
real `exact_game_core::Data` derives: each sample whole, every prefix,
and every byte xored with 0x01 and 0xff. The vectors compare outcomes
with `T::decode` and the writer's output with Rust's re-encoding. Ten
fragments cover every argument form, and twenty DecodeErrors cover
every variant and reason. The schema, evolution, conversion, path and
slot families also replay through the shared API. All 2,048 pass on
three native arms and on wasm32. The generated modules verify Lean on
both targets.

[observed] Mutation. kmutate seed 1 sampled 40 mutants from each API
file. Of shapes, values and diagnostics, 20, 12 and 16 survived. The
Rust vectors exercise valid graphs and the derive paths, but not the
API's own guards: handle validation, exact room requests, arguments
that are refused rather than asked for, and corrupted caller state. No
survivor exposed a wrong answer to a valid call. The survivors showed
untested contract edges, which new client tests now pin. The same
seed now leaves four, all equivalent: two `>` to `>=` boundaries whose
next clause decides, a writer state that only a hand-built writer can
reach, and a total that needs a 4 GiB slice. shared/regressions.json
replays 50 refused pairs on every check, in 2.6 minutes on two
workers. kmutate reports a mutated token but not its column, so
ambiguous mutants (`or` on a line with three) are replayed at every
occurrence.

[inferred] Weak points. No core row has consumed these modules yet,
so no integrated path or timing exists. The scope path has no Rust
counterpart and only the K clients test it. Render and
first_difference are not wrapped. Declarations come from the wire
form, so they are bounded by its nesting limit of 64 and its
refusal of repeated tags. The word request was an upper bound (eight
words per wire byte). After the audit (F3, E27) it is a header plus
eight words per node the decode reaches, counted by a pass that
stores nothing.

## Shared interfaces for game/render-core (STEER, 2026-12-15)

The refreshed STEER added two render-core entries: SortScratch (2,702
lines waiting) and Data::shape (309). It also raised the core counts
to 5,588 for Shape and 4,187 for Data. Each was published largest
first beside the core entries: shared/sort.lsrk and shared/fields.lsrk.

[observed] SortScratch reuses the crate's port. gd_sort is a stable
bottom-up merge over (key, index) pairs. gd_sort_step is the same
merge as a resumable state machine that asks for one comparison at a
time. gd_swap_next replays Rust's apply_permutation swap order. The
API adds request-and-retry room, the destination output, and permute
helpers for u64 and u32 values. Rust sorts (key, index) with
sort_unstable_by. Ties break on the index, so the order is total, and
a stable merge gives the same permutation for any consistent
comparison. With an inconsistent comparison the two may differ. Rust
promises nothing there, and no vector covers it.

[observed] Allocation behaviour. Rust's SortScratch grows two Vecs to
the largest call and keeps them. K allocates nothing: the caller lends
two u64 slices of 2n words and a u32 destination of n. A short slice
gets code 8 with the sizes to lend. A warmed caller therefore sees the
same pattern as Rust, with growth only at a new maximum. The growth is
the caller's own and is visible to it. SortFault::Allocate (reset the
warmed buffers) has no K meaning, so fault 2 is refused. The fault
belongs in the caller's growth path. The Rust vectors run all 216
sorts through one SortScratch, so Rust's side is warmed; each K replay
lends fresh fixed arrays, and the client test covers reuse of a larger
scratch for a smaller sort.

[observed] Data::shape. The snippet check in render-core compares the
declared field names with `T::shape()`'s record names in order. K
answers from the retained graph: gds_fields_match gives code 0 exactly
when Rust accepts, and otherwise names the unknown, misplaced or
missing entry. The STEER also asked for offsets, widths and scalar
types. Rust's `Shape::least` counts every leaf as one byte, so it
cannot give widths. K computes a width from the leaf kinds times the
enclosing array lengths. A field has no width (GD_NONE) once a Str,
Seq, Option or Enum is inside it, and offsets stop at the first such
field. The Rust vectors check each width and offset against the
encoded size of the field's value in every sample, from real derives.
They also require a field without a width to vary in size across the
samples.

[observed] Mutation. kmutate seed 1, 40 per file: sort 34 refused and
6 survived; fields 33 refused and 7 survived. Two survivors in sort
were helper results the API ignored. Checking them made the mutants
refusable. In fields, two survivors were redundant offset guards. They
were folded into one bound in which GD_NONE absorbs. The others needed
tests: room for a one-item sort, refusals in the u64 permute, an empty
trailing name, a short bytes slice and a damaged names stream. Each is
now a pair in shared/regressions.json.

[inferred] Weak points. Neither render-core module has a consumer yet,
so there is no integrated path or timing. No render-core lane is
present on this machine. The K comparison sort costs one call per
comparison, against Rust's inlined closure. That cost is unmeasured.
The width rule is a K contract: Rust has no width function. The
vectors show it agrees with the encoder on the sampled values, but
they do not prove it for every type.

[observed] Baseline (README.md, Measurement). sort-1M on 3214567e,
three alternating pairs each. With five key values K's stable merge
took 70–83 ms and Rust's unstable sort with an index tie-break took
125–146 ms. With full-range keys the pairs were mixed (124–159 ms
against 149–162 ms). The adapter differs: Rust permutes in place,
while K's harness gathers into a new vector. So this records a
baseline, not parity. [inferred] The tie-heavy gap is the likelier one
to survive a proper measurement: render keys (pipeline ids, depth
buckets) are tie-heavy, and a merge never compares indices.
Confirming it needs more pairs and an identical permutation step.

