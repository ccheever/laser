# Response to the independent route audit

The first audit covered a4758abd. The audit rerun used Laser 378c10b8
and the Exact3 toolchain rustc 1.100.1. The latest
[evidence.json](evidence.json) includes the subsequent shared table
checks on the compiler identified in that file. The original
Rust source is unchanged. Only the coordinator can assign rung 4.

## Round 2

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
