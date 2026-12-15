# Plan analysis research

The page export uses exact-plan's PlanPage and bit normalization unchanged.
The caller lends the word and retains storage. The scalar projection has
no heap allocation on either side, one u32 input and one boolean output.
The K ABI also carries a status. In the first eleven alternating million-call
samples (oracle/bench-initial.csv), median Rust took 537456 ns and K 1599278 ns.
K includes an out-of-line ABI call where optimized Rust can inline. The
measurements are a baseline on a shared host, with no speed or replacement
claim. The paired checksums matched. After switching to the merged plan/page
implementation I repeated the same benchmark (oracle/bench.csv). Median
Rust took 1,342,544 ns, K took 3,345,559 ns, a 2.49 ratio. Each returned
500,000 true answers per million inputs. This is the scalar workload only.
Allocation accounting covers no dynamic storage, the four-byte word,
boolean and K status. It excludes RSS, call frames and compiler temporaries.
The vector harness lends 4,096 bytes of output and 16,384 bytes of work
for each call. The native adapter starts with 128 bytes and 128 u32s.
For an independent process measurement, I ran the same optimized
binary again in the benchmark output directory with
`LC_ALL=C /usr/bin/time -v ./bench`. The process peaked at 1,536 KiB
(oracle/bench-memory.txt and oracle/bench-memory.csv). That includes
both implementations, the loop, runtime and printing. It cannot
attribute resident pages to either implementation or predict application
peak memory.

The oracle includes the crate's inline page inputs plus seeded words and
invalid names. The retry convention discards all output beyond the returned
prefix. No user state survives between calls. The page comparison covered
6570 vectors in each build and Wasm, with five refused mutations.

All 61 vendored K files were checked byte for byte against the merged
plan, num, js/value, data/seam and base snapshot 002 sources.
The frozen Plan types contain nested records and booleans. A scratch join
keeps one declaration and lets helpers accept records within a module.

Viewport uses base_display for Rust-style lengths, checks grid capacity
before publication and treats validation of a fold separately from a
viewport. All 1431 cases matched on four builds. Nine mutations changed
observable results. The output sizes assume the portable u32 limit.

Device uses a static table of 35 rows with parallel indexes for policy,
needs, conflicts and narrowing. The byte-for-byte oracle checks every
platform column. Parsing stores at most three words per device, with
purpose spans into the input. All 815 cases matched. Lean needed a
separate line consumer. Invalid specifications discard the whole grant set.

Delivery has a separate development link for replay. The ordinary link
returns production authority for every tag. Base JSON validates complete
metadata. The permissive extractor scans immediate members even when later
data are truncated. A Wasm case starting with a quoted fragment exposed
an absent-member bug, fixed by checking the occurrence count before
unquoting. All 417 vectors then matched, with nine mutations rejected.

Plan scans use a read-only column projection. The local plan.lsrk supplies
string offsets, alias traversal and table indexing for this projection.
The first version had a local instruction width table. The merged Plan
decoder now supplies the step. code.lsrk bounds each reader to the body
and reads the first argument of the accepted instruction. layout.lsrk
commits the layout emitted by plan/code/generate.lsrk via the schema
projection of plan/tables/format.json at the pin. The K build has no
dependency on that JSON or the Rust tree. It assumes validated row links
and acyclic ancestry. The dependency union ascends once from each candidate to its owning arm. Sorted insertion
and string scans remain linear. No large-plan timing claim. The local
value reader in lib.lsrk canonicalizes boolean bytes, validates UTF-8,
depth and counts and discards malformed placeholders. The seam's merged
request.lsrk now supplies the 16 MiB host work limit. pa_answer returns a discriminant for BadArguments or Unavailable
and the exact payload. This local boundary remains because the seam
does not publish the matching Rust DataError interface. The 49 scan and 231 value cases include invalid code, alias and
cycle boundaries and declaration failures, with nine mutations each.

Tools receives already constructed Shape and serde_json::Value nodes as
typed bytes. The local adapter passes through field iteration order and
numeric kinds. K selects the first diagnostic and renders mismatched JSON,
using base quote and number routines. The existing js/value port supplies
no matching Shape and serde_json node interface. The six inline inputs and
15 additional cases passed, with five refused mutations.

Surface record decoding uses a local iterative JSON reader because this
API exposes byte offsets and custom errors for malformed strings, keys
and numbers. It uses exact-num's num_read_decimal and a temporary tape
of eight u32 words per node, decoded text and 33 shape frames. Matching
89 cases includes duplicate escaped keys, surrogate pairs, list maxima,
missing records and published host fields. Nine seeded faults failed.
Native limits tests compare actual inputs one byte below the limit, at
it and one byte above it. The literal vectors cover the size message.

Viewport reads use operand offsets into the immutable bytecode and a
two-ended stack for temporaries and locals. K counts equal Code pairs,
marks reachable derives and subtracts paired action and argument uses.
The adapter passes each_code as a complete field projection. The key
uses exact-num's ShortestDebug for whole sizes. The 35 scan and 483
projection cases passed, with 14 rejected mutations including a two-hop
derive. Comparison and media order are observable.

## Ownership and dependencies

The parser allocates nodes by advancing the work cursor and returns the
first failure. Values, grants, sorted inputs, operand records and media
answers live in the candidate loans for one synchronous operation. A
failed attempt gives the caller no result prefix. It can start again
with larger backing. K has no finalizers, callbacks or retained addresses.
Views into inputs stay with the owner. The adapter can recover an original
string by id, a borrowed purpose by span or an immutable device by ordinal.

The Plan reader replaced the local UTF-8 test and count policy. The
full Plan value store requires Arena and cannot compile to Wasm on this
pin. The slice-only pa_value_bytes in lib.lsrk walks the wire directly,
using the shared reader and 66 pending-count slots. It validates a
placeholder before publication. The adapter materializes
already typed outputs using constructors so it can also carry unbounded
type defaults and explicit infinities. Field and type offsets, the
bounded derive alias walk and the local Shape carrier remain specific to
the loan interface. No analysis requires Rust serde parsing. space.lsrk
implements trim and token boundaries, strings.lsrk implements the two
escape policies and format.lsrk adapts decimal display to the byte writer.
The device table and compact rule indexes are committed K data.

Record imports at dc92ac9b support scalar fields. Neither the existing
mixed Plan module nor the analysis record arguments fit the new graph
boundary. All five shared analysis records live in types.lsrk. The
production join is also used for Wasm, whose target flag still requires
one standalone module. See BLOCKERS.md for reproducers. The production
assembly matched the independent join.py output byte for byte.

## Integration and misses

There are no dedicated test files. The Rust suite contains 28 inline
tests. The driver extracts those modules verbatim, records their digests
and requires the same test names as stock Cargo across analysis and the
nine tests in exact-plan-kernel-helpers. Many of the dependent tests touch
only vocabulary. oracle/wake.rs exercises its real activation path through
K, including a width comparison, query and match result. oracle/boundaries.rs
adds 12 comparisons against the stock native library. They include actual
delivery and surface byte limits, empty reads, Rust trait presentation,
infinite and negative-zero fields and a nested 66-level default. The
adapter also regenerates all ten oracle files for byte comparison. The
K-only tests cover short output and production authority. A separate
production Wasm smoke run required denial on all 111 admission inputs,
including valid development metadata.

Failures encountered during implementation and their disposition follow.

| Observed output | Correction |
|---|---|
| Rust E0514 when building the oracle | Pick rustc in the pinned workspace before invoking it from scratch |
| `device.function 30 failed Lean cutpoint check` | Extract the line step and group the four cursors in PaGrants |
| `integer literal 18446744073709551615 does not fit u32` | Use a typed u64 constant and a separate shift count |
| `--target requires a standalone K or Beam source file` | Join the imported base sources in scratch |
| `error: use of undeclared identifier 'LaserArena'` | Use the portable Plan reader and the local wire walk |
| `AssertionError [ERR_ASSERTION]: length 197`, `78 !== 69` | Check member presence before interpreting a quoted fragment in delivery |
| `AssertionError: if op==0:` | Make the mutation target unambiguous |
| `error[E0592]: duplicate definitions with name keyword` | Restrict declaration extraction and reject implementations and functions |
| `error[E0463]: can't find crate for exact_plan_kernel_helpers` | Use canonical rlib names for both explicit replacement crates |

The evidence covers the pinned schema, valid plan relationships and the
recorded malformed cases. It does not establish equivalence for all input
sizes, every diagnostic or every possible mutation. The plan projection
copies complete columns and some lookups still scan strings or rows.
Large plans, highly nested JSON, arbitrary floating-point round trips and
peak memory under sustained load need more measurement. Lean's residual
sites retain their runtime checks. Independent rung 4 review belongs to
the coordinator. Shipping Rust remains unchanged.
