# Independent audit response

The review confirmed all five scope files at rung 3. It found gaps in
the tests and a quadratic lookup. It reported no differing answer on
the unmodified implementation. The coverage ledger still counts 2,583
Rust lines at rung 3 and no downstream promotion.

## G1  Tab links, clock boundaries and decimal parsing

The stock generator now records the actual home link from the inlined
tree. The K replay compares that spelling with the requested link as
well as checking eligibility and screen construction. There are 23
new document vectors and 13 new native probe cases.

| Edit | Test that distinguishes it |
|---|---|
| m2, read the notfound flag as the tab flag | Documents 82–85 cover a second-row tab, a tab parameter, a parameter in the first row and a final colon. The first and third choose /b. A private case also has two tabs. |
| m6, skip ASCII A when folding | Documents 86 and 89 include quoted AUTO and REVERT-LAYER against declarations with those names. The lowercase spellings and adjacent nonletters are separate controls. |
| m1, exclude 12-byte keywords | Documents 88 and 89 and the native probe include both cases of revert-layer. The extra-byte suffix is a refusal. |
| m7, checked subtraction in the decimal slow path | The replay and probe include the reviewer's long mantissa. Documents 99 and 100 use 1e-28s and 5e-324s and trigger the checked borrow. Short durations, overflow, subnormals and halfway rounding are covered separately. |

In an isolated run the control passed all 28 selected tests. Seeding
one edit at a time failed 4, 2, 2 and 2 tests respectively in the order
above. The long literal alone did not expose m7 on this machine.

## G2  Replacement with a Rust answer

oracle/check.py now requires the ten original FFI calls and the new
cs_scope_page entry. It substitutes the original Rust impl Kind into
the adapter source and checks that cs_scope_what is reported missing.
It also deletes each call spelling independently. At runtime the
probe bypasses each K entry separately and checks both that the bypass
ran and that the Rust comparison detects it. The two Cargo suites
use a rebuilt wrapper without these controls.

## G3  Name lookup cost

K builds an index over the loader rows and an index for each timeline
table. Each candidate is checked by spelling. Local names use bucket
heads and an undo stack to handle shadowing and frame exit. The
original order of foreign owners is preserved.

oracle/scale.rs checks every output for 1,000, 2,000, 4,000 and 8,000
different calls. In bench.json the last two adapted samples took 10.84
and 21.94 ms, including adapter work. Rust took 1.15 and 2.43 ms.
The audit's 1,125 ms result came from another machine. The new
measurements support near-linear scaling on this workload. They do
not establish speed parity or bound all collision patterns.

## Additional review notes

The adapter lends full-width unit IDs to K in reverse pages of at most
1,024 owners per name. The probe includes three pages and units with
the same low 32 bits. K can discard unrelated entries in large loaders.
The old table of distinct u32 unit handles is gone. Growth of scratch
buffers saturates at the binding limit.

One limit remains. PLAN.md gives a single occurrence tree u32 indices
into its rows, text, lists and edges. A live projection larger than
those loans, including a single field larger than a slice, is still
unsupported. The unit test covers endpoint arithmetic. Neither this run
nor the reviewer allocated a multi-GiB File. The Rust projection is
recursive. The group still uses the sibling parser for requested screens.

The four shared base files match snapshot 007 byte for byte. The
motion selection is checked against its vendored sources. Both native
and Wasm builds work without a Rust tree. The local verification host
is Linux x86-64. The reviewer ran the preceding revision on macOS arm64.

## Mutation evidence

The first 400-fault sweep left 87 survivors. Additional private tests
check scheduler jobs with a full queue and each shorter capacity,
binding frames, ownership, error fragments, animation roles, exact
decimal bits and integer reciprocals. The new paging code changed
the candidate set in names.lsrk. The final sweep sampled 40 mutations
in each of the ten implementation files from 6,494 candidates in all.
It used kmutate with two jobs and a fast K replay. The full command
ran only after that replay passed.

| Stage | Rejected | Remaining |
|---|---:|---:|
| Relevant fixed K tests | 365 | 35 |
| Remaining replay and Rust probe | 29 | 6 |
| Focused three-arm rechecks | 3 | 3 |

The raw TSV retains the six survivors of the first two stages.
oracle/rechecks.json records three later refusals. The unmodified
join passed all three added tests. Each edit failed its own test.

* clock.lsrk line 69 must stop when the first diagnostic fragment
  fails even if the second would fit.
* names.lsrk line 53 must ignore the current unit even for a direct
  ABI call with mixed owners.
* names.lsrk line 91 must recognize a data binding by declared name
  when the alias is absent.

The remaining three edits change only the numeric conversion shortcut
or perform a redundant easing check. See mutation-survivors.tsv for
each reason. No timeout counted as a refusal. The content hashes in
oracle/mutation-cache.json include the joined K, test code, source
vectors, stock probe output, vendored files, adapter and compiler.
The check validates the raw rows, rechecks and equivalence list before
accepting the recorded counts. The sample is not exhaustive.

## Verification

The full check ran from a git archive with fresh Cargo and Laser caches
and the lane variables unset. The sweep ran concurrently. Its three
result files were copied into the archive before verification. All 60
non-Markdown group files there matched the checked-in inputs before
publishing evidence.json. The separate build without RUST_TREE produced
byte-identical standalone and graph K sources, native library and Wasm
binaries.

On compiler 3214567e the check passed 267 K tests on each of three arms,
193 Wasm cases with seven link comparisons, 152 Rust probe lines, all
13,086 available trees from 13,142 distinct inputs and three million
generated cases across role grammar, raw boundaries and File edits.
All eleven removal checks and all eleven runtime bypasses were detected.
The unmodified Rust suites passed 167 syntax and 78 dependent tests.
The clean full run measured 20.26 ms for 8,000 indexed calls and 2.30 ms
for Rust. The separate benchmark above is another sample.
