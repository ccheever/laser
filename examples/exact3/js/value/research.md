# JS value trial

The first slice checks RFC 6901 index syntax and target width. On native64
30,011 seeded and boundary tokens matched Rust. Rejecting leading zeroes
only on tokens longer than two made test_jv_array_index fail (0/1).
Lean approved 12 of 15 sites on each width. The host lends a slice. K
requires no heap for this operation. The oracle must use the pinned
Rust toolchain 1.100.1 (the default compiler rejected the rlib with E0514).
Clang 21 searches for wasm-ld-21. The recipe gives the existing rustup
linker this name in scratch.

The revised trial calls for a single paired workload. Results are below.

## Number output
All 60,009 Rust formatter fixtures matched, including signed zero, integers,
nonfinite payloads and subnormals. The fixed-array Dragon implementation
uses the limb primitives copied and prefixed from examples/decimal for
exact-num. It trades stack storage for heap traffic in arithmetic. K still
allocates the output. A loop over obj.count initially failed verification
with "function 23 failed Lean cutpoint check". Naming the limit fixed it.

## Parser
The original 20,000 seeded documents and their rewrites, 50,000 damaged
inputs, edge vectors, duplicates and both 50,000-member orders passed
byte comparison against the unmodified crate. The Rust suite reported
1,714 differing float reads in serde_json. K uses the local decimal port.
The cursor tracks the error byte and a UTF-8 correction. A parent link
replaces recursion. Strictly increasing keys are already linked. Strictly decreasing keys
need one reversal. Mixed keys use heap sort on handles by key and arrival,
then keep the last duplicate. Temporary nodes and erased
members live to the end of the call. The current tree path materializes
discarded subtrees, a memory cost relative to Rust's direct visitor.

## Vector conversion
The revised rules supersede the initial testing plan. The captured
vectors cover all 32 named cases plus a seeded group. The first 950
generated batches and two retained K probes passed all three arms in
99.15 s. Very wide objects were compared separately in native code.
A postorder type table with numeric references admits the 1,024-deep
hand-built option shape without permitting that depth in a plan.
The final native run matched 790 decode, 306 envelope, 12 plan and
24 shape equality vectors.
Local plan.lsrk and codec.lsrk implement the needed exact-plan subset.
The shared base tree in the merge has no numbered snapshot yet.

## IBSL
All 69 native layout, encode, decode and view traces matched. Initial
failure on encode vector 8 returned no answer instead of “TypedSlab row 0
must be a record with 3 fields”. A lower bound of five bytes assumed
the row was a record before validation. A unit value occupies one byte.
The corrected check widened both operands to u64 after the u32 spelling
caused a Lean cutpoint failure in jv_encode_rows. Reusable output uses
a private staging arena, so a refusal preserves all caller bytes but a
successful encode needs a copy. View validation builds its UTF-16 index
once, including a sentinel for each split surrogate.

## Rows
All 826 optimized and instrumented native replies matched. Among them 471
immediately repeated windows checked 134,990 retained hits. Eight small
boundary cases also run as one Pilot trace, including syntax failure,
retry, a duplicate value and a metadata-only envelope. Raw arrival links
preserve overwritten candidates separately from sorted member links.
The private Rust unit test forces a collision through thread-local state.
An external build cannot set it. The oracle carries the original input,
uses the test's assertion of eight for the retained count, and sets the K
collision switch. The public Rust answer still supplies the value bytes.
The ordinary native replay also exercises the bucket cap.

K stores raw and canonical bytes and compacts live ranges on settlement.
Cache lookup follows parsing. The direct Rust visitor can skip parsing a
hit, and can return another reference to the same Items. K returns a
copy of the canonical bytes. Identical K output and hit counts cannot
establish Rust pointer identity. Type IDs are local to one schema. A host
must give a new schema a new cache.

## Projection and representation
The local exact-plan subset covers tagged value bytes, memoized shape
construction, field access, shape equality, list maxima and string enums.
Both height and construction count survive repeated queries. Tests now
include unknown type IDs, cycles and missing element types. The compact
spec carries names and ranges inline. It uses sentinels for absent
string-table entries and invalid field ranges. The K builder reports
these failures on traversal. Four additional Rust queries cover both
failures in each source mode. The reader in native.lsrk accumulates a
u64 and applies
a rounded decimal power to match serde_json. Ordinary module text uses
the exact reader. The 24 projection probes include both body modes,
a numeric rounding difference, overflow, missing members, an enum miss
and ordered GraphQL error handling. Early diagnostics
used JSON string escaping. K now renders the first 40 scalar values,
an ellipsis for a longer input and Rust-style control and grapheme
escapes. unicode.lsrk holds Unicode 17 category and Grapheme_Extend
ranges, generated from the installed Node property data with
`node oracle/unicode.js > unicode.lsrk`. The table is static. K performs
all classification, truncation and formatting. Probes include combining
marks, an astral character at the cut and nonprinting characters.

The transfer module marshals a sorted tree into the public Rust return
types. It leaves error choice, key resolution, scalar conversion, slab
validation and offsets in K. Reopening a slab across adapter calls
is an extra cost. The final encoder sends the typed tree directly in
preorder. This preserves tagged float values without another parse.
The adapter retains Rust's native container traits and shared wrappers. The private Rust visitor
still runs for reply_reusing. No attempt was made to emulate pointer
identity by interning answers in Rust.

## Compiler and proof
At dc92ac9b public integer-only record definitions can cross files.
The existing private declarations occur once. Shared functions also
exchange records, arena loans, a target-sized value and booleans. The
update removes no join here. A pop before child iteration led to a Lean
cutpoint failure on both equality helpers. An append-only queue with a
cursor passed, at a cost in peak live entries. The native build verified
with 902 of 1,480 sites approved, 578 residual sites and 522 emitted
checks. Forcing checks emitted 791. The transfer build approved 923 of
1,510 sites. These are compiler reports under entry assumptions, with
no independent proof of termination or machine code. The full Wasm
build failed on LaserArena. The small Wasm driver needed the address of
the slice descriptor as the first argument. Four checks passed after
fixing the call.

## Final differential coverage
All 182,184 operations matched in each native run, including the forced
checks with ASan and UBSan. The 1,004 laser tests covered 181,364
operations in three arms. Totals include repeated probes for the separate
modules. The 818 original row-cache operations and two 50,000-member
objects lack Pilot evidence. A 5,000,001-step reduced loop exhausted
Pilot fuel, and copies of large slice arguments make wide cases expensive.
Splitting a single object or resetting a source partway through a sequence
changes the operation. Those cases keep the lower rung. The 4,096-row
slab cases, views and wide shapes ran in all three arms.

All 21 source mutations built with Lean and returned false on their
witnesses. These checks use optimized native code. The first expanded
plan mutation initially selected an invalid plan that never constructed
a row. Selecting a successful DAG made the seeded error observable.
The pinned adapter returned an identical harvest. Rust still owns
the lifetimes of native shared values. In particular the pointer equality
assertions run on Rust Rows even when other calls are redirected.
The dependent exercises declared-source selectors. The slab suite
runs against the K adapter in the crate, and is recorded conservatively at
rung 2 because this dependent does not consume slabs.

## Single timing observation
One invocation of ./check.sh bench on the shared host parsed a fixed
mixed document and wrote compact JSON 10,000 times per sample. Each
iteration checked against the same expected bytes. The order alternated.
This run preceded the monotone-key fast path and expanded enum diagnostics. The requested single run was kept.
The Rust path allocates the returned String. The K path stages output
then copies it to a reusable 512-byte loan. These results have no
statistical or release significance.

| Pair | Rust ns | K ns |
|---|---:|---:|
| 1 | 6941558 | 6318717 |
| 2 | 6892546 | 6319629 |
| 3 | 6860496 | 6371917 |

GNU time reported 138,332 KiB maximum RSS across the whole command,
including compilation. This observation cannot separate runtime memory
by implementation.
