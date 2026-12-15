# Scene experiment

The pinned Rust source is fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
I started on compiler af0e038d40604495d1dd9d5f1d0fccee0baa4487 and
reran the joined program on dc92ac9bdf9c69cb80b57c2959c232341494323a.
The ledger distinguishes behavior in a file from completion of that file.

## What the evidence covers

The recorder produces 16 groups with 1,545 records and 261,508 bytes.
These are records, including resets, requests and operations in traces.
They do not represent 1,545 distinct Rust test functions. Each generated
K test reconstructs its inputs and checks the corresponding Rust results.
The group hashes and command results are in evidence.json.

| Group | Records | Compared |
|---|---:|---|
| keys | 39 | Node key and saturated table mask |
| payload | 74 | Reorder rejection, optional key and four strings |
| roles | 99 | Core and image ordinal, absence and original error string |
| styles | 64 | Presence and all 18 words of ImageStyle |
| trace | 192 | Publication, take, refusal, base, content and readiness |
| frames | 36 | Physical frame coordinates by bit pattern |
| tabs | 2 | Native selected entry coverage for the two unbound tab fixtures |
| exgl | 94 | Versions 1 to 3, raw and Base64, full documents and error text |
| layouts | 37 | 201 fields and four padding spans against rustc |
| apply | 101 | 16 resets, 56 applies, 29 resolves and 33 refusals |
| wire | 115 | 49 shadow and 66 motion operations, including 77 refusals |
| pairs | 41 | 37 ordered replacement pairs across the inputs, four indexed calls |
| traits | 261 | Native commands and four UIKit input vocabularies |
| tiers | 340 | Tier decisions and 34 raising scopes |
| catalogue | 18 | Ordered selection across original, permuted and empty catalogues |
| measure | 32 | no_std run order, style, text, axis offers and raw metric bits |

The pair recorder compiles the original private fault-injection functions
from row_pairs.rs for the original assertions. It queries the public
unmodified Rust rlib for the production answer on each input, including
the inputs of the negative controls. The K mutants change field
eligibility, focus promotion, fallback matching, role filtering and
move detection. The live callback recorder supplies its observed sorted
positions and expects the same number of lookups. The internal held
visit counter is still Rust-only. K scans arrays when comparing rows
and uses bounded stacks. This trades the Rust bucket performance for
a direct equality check. There is no claim of matching asymptotic work.

The supplementary native comparison checks 20,022 reorder cases, 400 grid
updates and 13,200 frame projections, 600 role queries, 1,024 image
styles, 10,000 producer transitions and 10,130 mask and node-key pairs.
All matched. These are additional runs. Some inputs overlap the K vectors.

## Ownership and limits

K validates reorder JSON including escapes and surrogate pairs. The
decoded tuple cannot exceed its 1,024-byte source. It stages the result
before copying bytes and publishing four ends and a before-key flag.
Status 0 rejects, 1 succeeds and 2 requests more storage. Invalid UTF-8
requires a direct K test because a Rust str cannot carry it.

The grid uses stable slots and reverse sibling links. Invalidating
overlapping dirty subtrees does not duplicate changed nodes. Calling
code supplies the slot mapping. The three early pixel tests include
96 absolute edges across three scales and four offsets. The group in
the new recorder covers root frame projections. The rest of the
incremental behavior has direct K and supplementary native checks.

The producer owns a pending identity, an outbox and an acknowledged
base. Nonzero identities in this experiment represent distinct text
fixtures. Equality does not depend on hashing. The trace compares six
words per step. The producer still needs storage for arbitrary tables
and an incremental differ. The snapshot projection separately owns
validation of session, generation, base, child and text ranges, UTF-8,
replacement, parent uniqueness, movement and cycles. Only successful
staging swaps the buffers. The oracle compares every held ID, generation,
flag word, parent, sibling position and text after acceptance or refusal.
It retains the original refusal text in the recording and checks the
reason code in K. The snapshot ABI lacks full error text and most sides.
A complete apply must account for growth, copies and the touched subset.
The rebuilding implementation cannot meet those work bounds.

K implements EXGL, shadow and motion binary and Base64 runtime behavior.
The build-time emitters in other languages remain in Rust. EXGL requires
canonical padding. The effect formats allow unused low bits in the last
quartet, so they reuse the base alphabet with a different final-quartet
rule. A seeded negative zero exposed a real mismatch. K preserved the
sign of the blur while Rust's max with zero cleared it. Clearing only
the blur's sign on zero fixed the mismatch. Negative zero on offsets
remains intact. All float payloads travel as raw words.

The typed schema selector preserves input handles for untouched payloads.
A returned suffix applies the declared typography fields. Rust still
parses the source JSON, supplies interned names and materializes emitted
artifacts. The record-layout comparison reads type declarations separately
from rustc's offset and size answers. It checks offset and width of
padding. It does not compare emitted source names for padding spans.
The local role and native field lists come from scene/tables/scene.json
at this pin. Changes to the schema require new comparisons. K formats
the original authored-role diagnostic. Native command and field errors
are compared by rejection only.

The no_std measurement boundary represents loans with checked byte
offsets. An observer in the Rust harness logs the request and returns
supplied metric bits. It does no shaping. Cancellation, stale replies
and a retry are K protocol checks. The ordinary exact-schema paragraph,
markup, full style and inline run model are missing. No substitute
platform measurer or schema parser has been put into shipping Rust.

## Compiler findings

The base snapshot in the merged port had no number. vendor/base/SNAPSHOT
records the revision 4d4dd6e5b5cc91db54c0021e02af7e7c261869ee.
I compared both vendored files against that revision. base_validate
replaced the local UTF-8 validator. base_encode64 and base_decode64
supply the shared standard codec. The JSON tuple reader, whitespace and
token handling, array-based maps, field placement, checked byte cursors,
shape matching and typed catalogue selection are local K.

Update 1 permits importing public integer-only records on native builds.
There was already a single declaration of each type. It cannot remove the
join for SceneDelta passed into the side decoder, for checked private
state, for bool and f64 fields or for the two targets together. Shared
definitions remain in types.lsrk. The compiler team has reproducers in
the lane BLOCKERS.md. In particular the field name `out` consumed memory
during parsing. I terminated the affected tools and used `written`.
Repeating a u64 field width caused a Wasm link failure for __multi3.
Repeated checked addition respects the schema's maximum repeat of 32.
Moving loop bounds from expressions or fields into local integers and
separating token comparison restored Lean cutpoint checking. Residual
sites keep dynamic checks. Lean approval concerns portable safety claims.
It provides no functional equivalence proof.

## One paired workload

I ran `./check.sh bench` once after the rules changed. Each pair times
one million numbers modulo 128 from a fixed LCG seeded at 41. The two
implementations use the same four-million-byte u32 input and compare
wrapping sums. They alternate first position. Both kernels use scalar
temporaries and allocate zero heap inside the measured loop. K includes
an ABI status check per value. Rust may inline. This measures a scalar
boundary on a shared machine and gives no estimate of full apply cost.

| Round | Rust ns | K ns |
|---:|---:|---:|
| 0 | 818307 | 1347931 |
| 1 | 791768 | 1607721 |
| 2 | 793440 | 1346699 |
| 3 | 796284 | 1874561 |
| 4 | 795502 | 1607722 |
| 5 | 793390 | 1899038 |
| 6 | 801121 | 1340851 |
| 7 | 795032 | 1873049 |
| 8 | 799529 | 1601152 |
| 9 | 798577 | 1866880 |

Excluding the first pair, medians were 795,502 ns in Rust and
1,607,722 ns in K. An earlier thin-slice run predating the rule
change had medians of 789,513 and 1,854,301 ns. I made no tuning
decisions from the timing.

## Audit and integration

I checked all 46 paths against the reference using the brief's terminal
newline convention and compared all 20 test files byte for byte with the
scratch overlay. The unmodified adapter tests exercise several Rust
bodies outside the bypass. A passing case there proves no additional
row by itself. The platform build and private work-counter cases still
depend on the Rust implementation. For the row-pair production path
the ABI packer supplies parent and child arrays, removal IDs and
role ordinals. The K collector decides eligibility and match order.
Packing an entire held window may itself cost linear work.

The final joined replay had 35 passing tests across optimized native,
ASan/UBSan and Pilot. The freestanding Wasm instance ran the 16
scene tests exported without the replay scaffold. Verification on both
targets reported 1,167 of 1,980 sites approved and 813 residual.
The release archive was 184,562 bytes and the Wasm file 180,065 bytes.
Those sizes include the bundled tests and shared helper code. Neither
is a run-time peak memory measurement.

The stock scene unit suite yielded 53 passed, two failed and two
ignored. AppKit switch presentation and the expected generated Swift
switch spelling failed. The stock painted pixel target yielded three
passed and one failed because both hidden cases no longer need their
expected-failure entries. The iOS matrix explicitly refuses the missing
aarch64-apple-ios target. The lane cannot install it. No Rust expectation
or platform source was changed to obtain a pass. The shell check
propagates the integration failure after saving the results.

The final mutation pass rejected all 52 seeds. Each mutant was built
in scratch from its own production module and dependencies. For vector
mutants the runner reuses the recorded group and replay function. It
requires a scene test failure with sanitizer output. The dedicated
misuse tests can catch an out-of-bounds trap as well as a wrong value.
The check driver validates the ledger and links each rung 2 row to
its replay groups and tested modules before invoking Cargo integration.

## Audit after the compiler update

Scanned both joins for unknown calls, duplicate names, eq_at, f32, arena
construction and Slice[i64]. None were present. oracle/audit.py checks the
restricted vocabulary on every run. The pair replay alone has a 28,000
byte local plus two shape buffers and traversal scratch in callees. Reserve
1 MiB in both Wasm builds. Run the entire recorded replay on Wasm including
the large row-pair fixture. Snapshot 002 now supplies codec and text,
with the earlier base smoke tests retained separately in the oracle.

The sparse grid recorder uses stock Snapshot::apply and PixelGrid with
all three pixel_grid_tests fixtures. A second instance of the original
source observes the two private removals. An explicit reset separates
the extra sparse fixture from the last 96-node trace. The first run
omitted this boundary, so all three arms correctly refused it. Lean
rejected the initial monolithic replay step even with local range ends.
Moving the independent array reads to helpers restored certification.
