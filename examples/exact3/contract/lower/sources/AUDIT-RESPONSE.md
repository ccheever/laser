# Sources group audit response

## Round 3, F1 · Four surviving mutations

The reviewer found four changes that passed the previous suite and
reported no wrong result from the production code. I reproduced all
four survivors on the original vectors with compiler 3214567e. I kept
the K implementation intact and added 23 Rust-derived vectors and four
permanent negative controls. The final four rows of [seeds.tsv](oracle/seeds.tsv)
apply the exact mutations to the joined K, one at a time.

| ID | Input and Rust answer | Failing K test with the mutation |
| --- | --- | --- |
| A2 | With a matching view, an absent owner selects the module. Both an empty owner and a nonempty owner exclude it. An absent owner without a view also yields no row. | `test_cl_sources_800` |
| A5 | A parsed served collection using `foo(1)` leaves the otherwise unused module out. The same collection using `foo()` publishes one source. | `test_cl_sources_800` |
| A6 | A handler excludes both `schema:` and `schema:x`. It admits `schema` and `schemax`. An import still admits the exact prefix. | `test_cl_sources_800` |
| R3 | Rust accepts `X-Build-9`, `8` and `0` suffixes and rejects slash and colon. The other cases check both ends of the ASCII letter ranges and neighboring punctuation. | `test_cl_sources_810` |

[Module cases](oracle/modules.rs) call the selection code extracted
from the pinned Rust file. [Header cases](oracle/requests.rs) run parsed
requests through Rust check. The replay compares returned rows and
ordered diagnostics, including the offending line. The R3 seed targets
the token check independently of the similar digit test for secret names.
[The generator](oracle/generated.rs) also exercises these header digits.
Against an R3 native library, both the new fixed packet and a separate
generated request with only the old packets available failed on
`X-Build-9`. The latter found one diagnostic where Rust reported zero.

I replayed the other seven mutations from this review under Pilot.
A1, A3, A4, T1, T2, R1 and R2 each failed a test. All eleven review
mutations are now distinguished. Run `./check.sh` for the four F1
controls, all prior permanent controls and the Rust comparison.
[Evidence](evidence.json) records the current compiler, counts and
per-file sweep pins. [Research](research.md) records the failure history.

The clean archive passed 103 three-arm and 103 WebAssembly tests
on the 825 vectors. The 20 permanent controls each failed a test.
The changed focused replays in request, request_messages and
module_sources triggered 120 fresh mutations on 3214567e. Of those,
118 failed and two were already documented as equivalent. The other
nine files retain 360 results on 91ed8193. Both affected Rust paths
return to rung 3 after the unchanged Cargo suites, all 19 probes
and all 34 bypass controls passed. No row remains below rung 3.

## Earlier reviews on 91ed8193

The following results and timings are historical. The third reviewer
confirmed the escape, scaling and bypass fixes, including an adapter
that called K and answered from a Rust map. The nine base files in
snapshot 007 are byte-identical to their 006 versions. The current
run is detailed in [REPORT](REPORT.md).

### F1 and finding 1 · Unicode escape rejection

The old join mixed the lead's 006 radix reader and the group's older JSON
readers. The seven malformed substitutions in [modules.rs](oracle/modules.rs)
cover the owner value, escaped owner key, image scheme, null scalar, and
three places where an invalid escape could cause a rewrite. Each used
case failed in isolation against the saved stale join on native, sanitizer
and Pilot. The same focused run passed 14/14 after the refresh, including
seven other checks. Valid escapes and absent versus empty strings are
also covered.

All four private base files now match 006. Every check compares their
bytes and the five base files joined from the lead against the published
snapshots, prints the matches and requires the newest version. In scratch
the check refused a 005 JSON reader and a privately edited copy. The native
generator includes invalid plus escapes, surrogates, key extensions,
duplicate members, malformed numbers and truncation. It compares both K
entry points with serde_json on a million generated substitutes.

### F2 and finding 2 · Ascending keys

The 006 key tape uses merge sort. The native comparison tests both key
orders, checks owner and scheme, and compares the entire canonical edit
with Rust. The table shows minimum wall times in microseconds across three
attempts from the Linux archive run.

| Numbered keys | Order | Rust rewrite | K lookup | K rewrite |
| ---: | --- | ---: | ---: | ---: |
| 1,000 | ascending | 249 | 346 | 574 |
| 2,000 | ascending | 526 | 702 | 1,173 |
| 4,000 | ascending | 1,138 | 1,410 | 2,340 |
| 8,000 | ascending | 2,365 | 2,625 | 4,512 |
| 16,000 | ascending | 4,516 | 5,324 | 8,879 |
| 1,000 | descending | 185 | 1,775 | 3,340 |
| 2,000 | descending | 379 | 3,800 | 7,208 |
| 4,000 | descending | 791 | 8,144 | 15,416 |
| 8,000 | descending | 1,132 | 15,110 | 26,668 |
| 16,000 | descending | 3,212 | 36,666 | 70,907 |

The check enforces snapshot identity and exact results. Timings on this
shared host vary. Descending keys remain slower. Separately, inserting
sorted module declarations and comparing package conflicts can still take
quadratic time in the number of declarations.

### F3 and finding 3 · Returning Rust answers after calling K

The [integration runner](oracle/adapter/run.py) requires a positive call
for each of 34 host entries, including the new options shape name builder.
It then bypasses each entry separately. It requires the bypass to fire,
the recorded binary to exit with Rust test failure and a named test to
fail. A passing test run rejects the adapter. The test binary runs all its
cases because the first caller can legitimately expect a default value.

The [extra targets](oracle/probe.rs) exercise duplicate first positions,
state precedence, option parameters, a used effect, an empty versus absent
scheme, a gated sequence, a helper returning a GraphQL literal, an invalid
method, and a state-dependent launch. They run against the original Rust
and the replacement. Both unchanged Cargo suites run before these probes.

In scratch I repeated both root-name faults against the supplemental target.
One called K on the real arguments and the other used empty inputs. Both
then returned the original Rust maps. Both passed the positive tests and
both were rejected at the first bypass with
`cl_root_names_first bypass did not fail a test: 0`.

### F4 and finding 5 · Surviving mutations

| Review mutation | New check |
| --- | --- |
| X4 | Longer and escaped extensions of owner, images, scheme and effect. The mutated lookup fails test 200. |
| X7 | Eight helper expansions succeed and nine reach the limit. The earlier cutoff fails test 120. |
| X8 and M11 | A three-word stack exhausts after marking derive body zero. Reusing the same seen buffer with six words must find the forbidden child. The mutation fails test_cl_sources_retry_seen. |
| X9 and M12 | A truncated percent-encoded UTF-8 pair collides with one replacement character. The mutation fails test 470. The native check also compares every encoded byte pair. |
| M8 | The unchanged base_json rechecks the short tape. Its error maps to the same CL_NONE. See [equivalence notes](mutation-survivors.tsv). |

I replayed both lists in scratch against the checked Pilot interpreter.
Of the 21 review entries, including the two shared mutations, 20 failed
a test. Only M8 passed. I matched the expressions for X3 and X6 because
their reported line numbers differed from the checkout.

[Seeds](oracle/seeds.tsv) now include the four non-equivalent survivors.
The fresh kmutate sample also exposed three missing branches in the
module table checks. The new cases reject all three. In that run full checkouts with
kmutate reran 40 faults per implementation file and compared the results
to the archived sample, excluding elapsed time. The five equivalent
changes in the new sample have individual reasons. The ledger also keeps
M8 and one equivalent change from the previous sample.

### Earlier finding 4 · macOS linking

The launcher and mutation builder disable Cargo release LTO before
linking Cargo artifacts with standalone rustc drivers. The check still
discovers those artifacts through Cargo JSON. This uses the setting the
reviewer verified on macOS arm64. I reran on Linux x86-64 only.

### Earlier finding 6 · Short output

The module adapter now checks CL_NONE before slicing. It reserves storage
for the inserted member in the temporary string and tape, and doubles
the output capacity on a short write within the u32 ABI. A K test supplies
a one-byte destination. The compiled_effect probe uses 500 numbers that
expand on serialization and checks the full rewritten string after retry.

### Scope and reproducibility

The eight assigned Rust paths each have one coverage row. The options
shape name is built in K. The type checker supplies checked types, type
display and Debug spellings. The surrounding lowerer supplies scope,
expression, extension, origin and Plan operations. The adapter has no
serde decoder. The K-only check builds native and Wasm with RUST_TREE
unset. The main check writes its results under CARGO_TARGET_DIR. See
[README](README.md) for staging and [REPORT](REPORT.md) for the run totals.
