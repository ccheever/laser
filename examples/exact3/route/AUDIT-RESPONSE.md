# Response to the independent route audit

## Round 3 on 3214567e49

The reviewer ran aa4e82d684. I merged that revision and used the same
Laser pin, Exact3 fa6a2bcc and rustc 1.100.1. Commit c73ad37fce adds the
regressions before the implementation change in 622f216ff5. The verification
changes are in 640014774e. The [run record](evidence.json) gives the
full pins and counts. The earlier rounds below describe earlier revisions.

| Finding | Correction and check |
|---|---|
| R3-1 | A direct lookup builds a pattern index when slot 8 is empty. Repeated calls reuse the published trie. The old K returned null for all seven successful Rust probes. Vectors 5610–5619 exercise those hits and three misses on `/x/../a`, `//../~` and `//../a`. The direct-lookup mutation fails at 5610. The additional runner test checks visit counts. |
| R3-2 | Vector 5620 has the `/da`, `/ac`, `/a`, `/ac` probe chain after home. The duplicate is shadowed at row 4. M5 misses it and fails here. Vector 5621 ends in `/ad` and passes validation. |
| R3-3 | The shared prefix test finds both `a` and `ab` after publishing names `0`, `a`, `ab`. The text test compares three and four remaining header words. S2 and S4 each fail the corresponding test on the mutated module. The shared module adds no Rust coverage. |
| AF1 and R9 | 56 public computing entries are enumerated from the adapter, including all seven macro verbs. Each result agrees with a stock Rust probe. Injecting its matching early return suppresses the generated binding call. An independent edit of canonical to call exact_location directly fails with `K skipped by canonical`. For 56 separate type-checked builds that invoke K and substitute the Rust fixture result, the reviewed source digest rejects each edit. This digest also requires review for innocuous adapter changes. |
| F7 and N-2 | The old adapter returned `route-capacity` on the larger table. Growth now saturates at u32::MAX. The integration probe checks 218,303 and 218,304 rows and publishes and searches the latter. Rust acceptance at this size remains inferred. Host memory and the u32 loan still bound the interface. The adapter cannot stream an individual field larger than the ABI. |
| N-1 | The reader now rejects the 128th open container. Vector 5622 reaches 127 and fails with a stricter bound. The native harness checks acceptance and refusal at 126–129 against serde. The three-arm private test checks the 127/128 pair. The encoder retains its independent depth test. |
| N-3 | Vector 5609 remains in the three-arm replay. The nonterminating N3 edit from the earlier audit is excluded from all mismatch totals. |
| R2-3 | The check verifies compiler, source, fixture, vendored, script, ledger and result hashes. Four 40-edit sweeps refused 143 changes initially. Two new tests refused nine more on replay. The [ledger](mutation-survivors.tsv) explains the remaining eight. Seven isolated changes to implementation, tests, vectors, base, replay code and recorded results each made verification fail. |
| R10 | The lib.rs row is partial. The K codec covers typed route requests. The integration copy still uses serde traits for Params, Route, Table, Match, Destination, Entry, Tab, Router, CheckError, PathError and Refusal, and Rust provides borrowed iterators. Typed serde errors and arbitrary serializers remain Rust work. |
| R11 | Seed 221909048 exercises one million cases per operation for eight URL and five table operations. Another million envelopes go through each of route_run and route_again. The two readers agree with serde on all 505,178 refusals and all accepted lookup answers match Rust. |
| R1 and R13 | The linker selects artifacts only from locked Cargo JSON messages. The sole vendored base file matches snapshot 007 byte for byte. The standalone K build also passed with RUST_TREE unset. |

The historical 560-change sweep belongs to Laser
`378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe`. The recorded tree is
`1bbbf62b6b:examples/exact3/route` (Git tree
`9f87ad9cfca343392efaaae3617c39dd01ef8287`). The older numbers are
excluded from current evidence. The four updated files have new results
in [oracle/sweeps](oracle/sweeps). No new review credit is claimed.

## Round 2 (historical)

The reviewer reproduced the preceding run on Linux, confirmed all eight
coverage rows and verified the ten corrected answers. The coverage and K
implementation are unchanged in this round.

| Finding | Change and verification |
|---|---|
| R2-1 | Vector 5609 checks row 1 with parent walk 1 → 2 → 3 → 2. Rust and K report `route-parent-param` on row 1. The three-arm sample includes this input. In a separate native run, N3 (`h[marks+p]=p+1`) matched all 5,609 earlier vectors and timed out after five seconds on 5609 alone. The 62 named mutations count only mismatches and exclude this timeout. |
| R2-2 | The evidence writer now keeps the Lean site total separate from each test batch size and checks the recorded total against approved plus residual sites. The audit certificate reported 1,694 approved and 277 residual, giving the integer 1,971. |
| R2-3 | The README identifies the separate 560-edit sweep, its command and its ledger. The sweep figures below are from the first round. |
| F7 | The README gives the first refusal for the six-digit parent chain and distinguishes the measured K boundary from inferred Rust acceptance. |

## Incorrect results

I added the ten audit requests in commit 02346021b before changing K.
On the old library all ten disagreed with the Rust reference. The three
validation calls and the indexed control agreed. The new library agrees
on all fourteen. Numbers below are zero-based vector IDs.

| Finding | Change | Check |
|---|---|---|
| F1 | rtBind returns the empty parameter map for a fallback. rtChain copies only present bindings. | 5315–5320 compare two matches, two chains and restored push and go. The old result added x to the expected map containing only id. |
| F2 | rtFirst checks the raw first segment only in linear lookup. Only ASCII letters, digits, hyphens and underscores enable the shortcut. | 5321–5323 require null, null and an empty chain for /b. The indexed control 5328 still finds row 1. |
| F3 | Synthesized ancestors need an owner check whenever the raw pattern contains a colon. | 5324 drops p between home and c. The later literal-only control 5550 keeps the ancestor. |

The extra unchecked-table tests also exposed a projection defect. When
names repeat, Rust projection uses the last declaration and path lookup
uses the first eligible one. Vector 5575 first returned route 2 in K and
route 6 in Rust. A separate projection map now returns 6.

## F4. Reproduction

Run `bash check.sh` with the environment described in [README.md](README.md).
The command resolves its own directory. It tries compatible Rust libraries
by linking, builds shared C with PIC, accepts compiler and archiver
overrides and discovers the SDK only on Darwin. Pilot builds its libraries
from the pinned git archive and links Cargo's named library outputs.
The default destination for the new evidence is
`$CARGO_TARGET_DIR/route-check/evidence.json`. The run leaves tracked files
alone. The scratch integration copy includes a separate capacity test only
after the original suites have run.

I ran the check from outside the checkout on macOS. A separate
`bash oracle/build.sh` with RUST_TREE and R unset produced the same joined
K and verified native and Wasm builds. The packed K is committed in
oracle/packed and its regeneration must match byte for byte. I did not
have a Linux host for this rerun.

## F5. Mutation testing

The 16 reviewer edits are now named seeds in oracle/mutate.py alongside
the 46 earlier seeds. A named change must compile and produce a specific
vector mismatch. The extra tests include all nine previously adapter-only
operations and a scalar operation exercising all four geometry exports.

| Seeds | Checks |
|---|---|
| A1–A4, A8b | Trailing space, digit 9, closing brace, closing parenthesis and identifier start. See 1882, 5333, 5359, 5365 and 1870. |
| A5, A11 | Cyclic parent and empty wildcard segment at 5413 and 5416. |
| A6, A9 | Flush hinge and saturated outlet end at 5430 and 5431. A9 reports arithmetic trap status 2. |
| A7, A13 | Regular and compact defaults at 5468 and 5432. |
| A8a, A10 | Dismissal scan and go revisit at 4876 and 4535. |
| A12, A14 | Escaped surrogate pairs at 5522–5523 and escaped U+07FF at 5517. The request bytes retain the escapes. |
| A15 | The zero-argument plural at 1896. |

`bash oracle/km-all.sh` runs kmutate on the eleven implementation modules
and three unchanged vendored files. Each copy joins its own K, compiles
with Lean and forced checks, runs the private tests and compares against
the compressed Rust vectors. The 40 seeds per file are a sample. The
per-file results total 560 edits, 507 refused, zero timeouts and 53
accepted. The [survivor ledger](mutation-survivors.tsv) explains every
accepted edit, including 26 edits outside the two functions selected from
base/text and 10 edits to the hinge test itself. The ledger checker
requires the same multiset of files, lines and edits. The sweep is separate
from the 62 named seeds run by check.sh.

Additional cases cover malformed JSON, UTF-8 edges, exact allocation and
output bounds, repeated split specifications, ordering on inactive tabs,
empty keys, context and ancestor work counts, uninitialized table images
and refusal without publication. The three loops named in the steering
file now check the indexed conditions inside their bodies. The JSON
encoder test verifies 128 levels and refuses 129.

## F6. Scope of parity evidence

Only 62 distinct vectors ran under laser test on the word implementation.
All 33 operations are represented. The two batches passed 48/48 and
46/46, including the same 16 K tests in each batch. The number of distinct
three-arm vectors is 62. Every full input ran on optimized native, forced
ASan/UBSan and Wasm32. The generators transcribe Rust test inputs and add
seeded cases. The unmodified crate computes the answers.

The separate packed replay uses the interpreter library. Its plan covers
5,606 full inputs, 1,024 pieces from vectors 2108 and 2109, and two shorter
payloads for 167 and 5252. It keeps the three 200-screen inputs intact.
Both packed native builds ran 6,636 cases including the four originals.
The evidence writer checks each Pilot vector and piece identifier once.

## F7. Memory and refusal

K uses one generation-mark array for parent walks and stops at previously
validated parents. All-literal shadow checks use a temporary hash table
with collision verification. The host still supplies a monotonic region,
copies the private live prefix for each indexed request and sets the retry
budget. A short loan never publishes partial output. After exhausting the
budget the adapter requests a K-authored error in a separate reserve.

The separate adapter test accepted 218,303 rows and returned
`route-capacity` at 218,304 for check and checked publication on the
six-digit parent chain in oracle/adapter/capacity.rs. The limit is
67,108,864 words. The first failing row count varies with the workload.
The original Rust check has no such fixed limit. This probe measures the
adapter limit. It does not run Rust validation at that size. Infallible Rust methods
still require a representable loan and available memory.

The adapter retains Rust records, serde and trait glue, borrowed iteration,
reference conversion, callbacks and atomic aggregation. It does not
provide Rust const evaluation for geometry that invokes K. Geometry and
routing decisions execute in K. The portable JSON request assumes typed
fields and unsigned integer syntax. See coverage.csv for the runtime scope.
