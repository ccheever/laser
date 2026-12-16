# Location audit response

## Round 3

The third audit covered `location/src/declared.rs` only and refuted it
with five wrong results on generated route tables (F1 to F5). All five
are fixed in K, each has a fixed vector that failed before the fix, and
`check.sh` now generates tables of the kinds the reviewer used. The run
described here is at Laser 91ed8193ec878057442a32463ff2c33e4a7b57be.
Figures for the whole run are in research.md and evidence.json.

### The five findings

| Finding | Change in K | Named mutation |
|---|---|---|
| F1. Wrong refusal when `default_context` names a static-pages tab with a capture | `loc_check_row` in model.lsrk also refuses when the implied target has pages and a capture. `loc_route` stores the implied context only when it is not empty. | r3-f1-implied-pages |
| F2. A leading `:capture` was dropped when the pattern has no leading `/` | `loc_declared_params` in declared.lsrk splits from byte 0 and tests the first byte of each segment for a colon. | r3-f2-leading-capture |
| F3. `StaticPages` on a `notfound` row that shares a live row's name was ignored | `loc_declared` collects page domains by name over all rows, then assigns them to the live rows. | r3-f3-notfound-pages |
| F4. A row with both `notfound` and `tab` lost its tab flag | The table frame has a fourth flag, `B`. `loc_is_notfound` and `loc_is_tab` both accept it. | r3-f4-notfound-tab |
| F5. `match_route_names` with an empty name or a name holding a newline | Each returned name is framed by a little-endian u64 length (`loc_emit_text`). The adapter reads the frames (`Reply::names`) and sends each address as an escaped field. | r3-f5-framing |
| Gap: `d6-tab-with-req` survived every vector | The reviewer's witness is now a vector: tabs `/t1/:id` and `/t2`, `detail` at `/detail/:id` with parent 0, URL `/detail/42`. | d6-tab-with-req |

I recorded the new inputs first and replayed them against the unfixed K.
That run, kept in the lane's scratch as `r3/before.log`, ended with
`vectors 164729 matched 17 failed`: five in operation 25, one each in
26, 27 and 28, and nine in 29. The lines it printed include

```
FAIL #1963 op=25 ... expected=1 detail actual=5 item
FAIL #1965 op=27 ... expected=8 id actual=0
FAIL #1967 op=26 ... expected=1 home actual=0
FAIL #1970 op=29 trap=0 mismatch=7
```

for F1, F2, F3 and F5. The nine failures in operation 29 are not all F5:
the recorder had already been changed to write framed name sets, so
earlier records with a non-empty answer, such as #1795, failed on the
old K as well. All of them match now.

`oracle/round3.rs` records 108 vectors (records 1,962 to 2,069). Besides
the findings it holds the inputs that close sweep survivors in
declared.lsrk (lines 83, 160, 168, 182, 197), model.lsrk (312),
restore.lsrk (75, 77: version-2 trees with a fragment at every depth)
and values.lsrk (148, 151: an explicit context replacing a declared root
that is also the parent), and 32 records for `Routes::unmatched_url`
(operation 30), which had none.

The six mutations in the table bring the named Wasm set to 65. All 65
compiled and produced an answer mismatch in this run.

### The method: generated tables inside the check

Fixed vectors missed this file three times, so the check now runs two
seeded generators against the unchanged Rust crate. Both print the first
mismatches with their whole input and fail the check on any difference.

`oracle/fuzz_declared.rs` builds route tables and URLs and compares nine
entry points, a million cases each: `canonical` with and without a URL,
`canonical_with_fragment`, `canonical_typed` with and without fragments,
`canonical_resolved`, `match_route_names`, `canonical_entity_key` and
`canonical_entity_key_for_policy`. The first 20% of tables are
well-formed, the next 20% general and clean, the last 60% unrestricted:
static-pages tabs, `notfound` rows that share a live name, rows with
both `notfound` and `tab`, patterns without a slash, empty names and
names with a newline, parents out of range, and zero to six rows. The
run reported `fuzz_declared 9000000 matched 0 failed`, with 808,935
successes and 8,191,065 refusals compared by reason, detail and fix.
`undeclared` is compared once.

`oracle/fuzz_url.rs` compares 26,000,000 cases: a million for each of
the eleven URL functions, a million each for `Query::read` and the
stored-tree reader, and a million for each of thirteen calls on typed
tables. It reported `fuzz_url 26000000 matched 0 failed`.

`declared.rs` is `complete` again on that basis. I wrote my generator
from the audit's description. The reviewer's own generator has not been
run on this revision, so its rerun at the freeze is still the test.

### What is not generated

- The thirteen typed-table calls in `fuzz_url` run on four fixed tables
  with generated URLs, stored bytes and redirect rules. Only
  `fuzz_declared` generates tables, and it reaches table construction
  only through the declaration builder. `Routes::new`,
  `with_static_pages`, `observed` and `check_path_patterns` are never
  compared on generated typed tables with outlets, explicit contexts or
  presentations.
- Calls that take a typed value or a callback (interface operations 50
  to 54, 56 to 66, 68 to 77 and 79 to 84) have fixed and harvested
  vectors, guard tests, the probe and the adapter suites only.
- The three alternative spellings (operations 40 to 42 and 90 to 92)
  are private to Rust's tests. Their vectors come from seeded generators
  at harvest and are fixed after that.
- The measurement traces (43 to 48) and the `Refusal` display (49) are
  fixed vectors.
- A live declared row with an empty pattern and static pages is not
  compared at all. Rust itself panics on it at model.rs:638
  (`&pattern[1..]`), so `fuzz_declared` clears the pages for that
  combination. K's answer for that input is unchecked.

`model.rs` is therefore `partial` in coverage.csv, with this remainder
and the serde derive below.

### R9 to R13

- R9. `oracle/adapter/skip_k.sh` runs inside the check. It replaces the
  K binding with one whose every entry returns 0, and separately with
  one where only the stack call does. The integrated exact-location and
  exact-route suites must fail. All three seeds were refused
  (skip-k-location, skip-k-route, skip-k-stack).
- R10. No oracle or adapter file derives a serde trait. The Rust crate
  itself derives `Serialize` and `Deserialize` for `Reason`
  (model.rs:18), and nothing replaces that derive with K. K holds the
  ordered variant names and indices, compared by the 11 display vectors.
  That is not a serializer, so `model.rs` is `partial`.
- R11. See the two sections above.
- R12. Refusals are compared by reason, detail and fix in every
  generated case. The Rust panic above is the one input class left out.
  Capacity refusals: one-MiB URLs pass after one retry on all three
  builds, and no request near a gigabyte was tried.
- R13. The vendored text helper moved from `vendor/base/001/text.lsrk`
  to `vendor/base/text.lsrk` and is byte-equal to base snapshot 006.
  The check runs `../base/refresh.py vendor/base` and fails when that
  script or its snapshots are absent. This run printed
  `vendor/base: 1 files match 006, copied 0`.

### File sweep, repeated

I ran `kmutate` again on all 26 implementation files (`--max 40 --seed
1`): 997 changes. `mutation-sweep.tsv` has one row per file with the
columns `seeded`, `round2_first_survivors` (265 in total),
`round3_first_survivors` (44), `final_refused` (970) and
`final_survivors` (27).

Of the 44 survivors at the start of this round, 27 change nothing
observable and 17 had no such reason: two in restore.lsrk, two in
values.lsrk and 13 in `vendor/base/text.lsrk`. The new vectors refuse
the first four. The guard test `test_loc_base_edges` refuses the 13.
`mutation-survivors.tsv` explains each of the 27, and two earlier cases
marked `initial-` that the current sample no longer draws. I rechecked
both by hand and they still pass for the stated reason.

The compiler binary was replaced by 91ed8193 while that sweep was
running, so I ran all 26 files again afterwards, wholly at 91ed8193.
Every change got the same verdict. Sweep refusals still include
failed builds, traps and the 15-second timeout. Only the 65 named
mutations require an answer mismatch.

### Reproduction and runtime

The reviewer's run did not finish in 38 minutes on a host with a load
above 200. The check is not shorter now. The two generators add about
four minutes. On macOS arm64 with warm caches the full run took 13
minutes 34 seconds. I have no Linux timing.

`check.sh` asks `pkgutil` for the macOS 26 SDK when `SDKROOT` is unset,
and contains no lane path. A clean `git archive` of this directory and
`../base`, run with an empty environment plus the tool variables and no
Rust tree, completed `bash check.sh build` with 3,010 of 3,584 sites
approved.

## Round 2

This section describes the round-2 revision. Its counts (164,728
vectors, 59 named mutations, 22 survivors, 8 minutes 34 seconds) are
history. Round 3 above has the current ones.

### R2-1. Legacy fallback

I reproduced the production failure before changing K. With detail before
the home and inbox tabs and a missing route, `/nope` produced
`FAIL #0 op=25 trap=0 mismatch=3`. Rust returned UnknownRoute with detail
`home` and K reported success. The reconstructed matrix produced 119
mismatches. The reviewer reported 97 on their matrix. The audit supplied
the minimal input and the table and URL categories, without the full binary
corpus or an exact list of all strings.

The legacy path in loc_fallback now copies places, contexts and the
implied context from the first live route before validating the one-row
fallback table. An inherited reference to home therefore fails lookup with
Rust's detail and fix. The typed and fragment-aware paths still build an
independent fallback. The adapter continues to send legacy calls through
operation 25.

The first 1,680 records in oracle/round2.rs use 12 tables, two parameter
sets and 23 URLs. The three URL operations have 552 records each, plus
24 construction checks. All 20,767 operation-25 records now match Rust.
The r2-fallback mutation removes legacy inheritance to recreate the defect.
The declared.rs row remains at rung 1 pending independent review.

### R2-2. Stored values and projections

| Mutation | Regression check |
|---|---|
| n1 | Operations 16 and 17 restore 64 destinations and refuse 65 with the stored count diagnostic. Private tests distinguish the generic tree limit. |
| n2 | A column in a modal or phone-only modal inherits its enclosing pane. Operations 19–22 trace both widths, including a nested outer outlet and cold Back. |
| n3 | The recorder edits a two-outlet Rust serialization. Repeated names fail and reversed names reserialize in sorted order. |
| n4 | An optional unsigned parent parameter and text child parameter share the name q. Numeric, non-numeric and absent values check inheritance and projection. |

The recorder includes the five stored cases through both restore forms
and ten trees through eight operations. Further cases exercise depth,
invalid frames, owner lifetimes and context chains. The named Wasm suite
reinstates all four mutations and requires observable result mismatches.
All five new seeds produced a trap-free difference. The following
indices start at zero within each operation's corpus.

| Seed | Operation | First index | Observed difference |
|---|---:|---:|---|
| r2-fallback | 25 | 0 | Outcome |
| n1-stored-limit | 16 | 4 | Refusal detail |
| n2-modal | 19 | 4 | Projection bytes |
| n3-restore-insert | 17 | 1 | Outcome |
| n4-inheritance | 19 | 0 | Outcome |

### R2-3. Missing refusal sites

The comparator checks the complete reason, detail and suggested fix.
The committed subset is regenerated and checked for each of the ten fix
strings on every full run.

| Rust path | Operation and input |
|---|---|
| codec.rs | 13 rejects an empty outlet name. 72 encodes a raw destination without its required path parameter. |
| model.rs | 56 submits an extra parameter, the wrong kind and a page outside the finite set. 16 and 17 read an explicitly stored implied context. |
| redirect.rs | 24 rewrites with a missing target mapping, a missing source capture and a valid mapping. |
| restore.rs | 16 and 17 check the 64/65 destination and 8/9 level boundaries using edited Rust serializations. |

### R2-4. Reproduction and runtime

The full check passed in 8 minutes 34 seconds on macOS arm64. It ran
from outside the checkout with a warm target and compiler cache. The
check takes the compiler pin from K_PIN and records the actual
rustc version. It verifies the committed mutation corpus and runs two
focused Pilot batches concurrently. It retains all prior checks. Every
guard test lends a local array to its helper when it needs private indexed
state. This avoids repeatedly executing identical zero-argument tests in
the verifier. See research.md for the completed run, the two interrupted
development runs and the reviewer's loaded-host timing.

### R2-5. Reading and coverage

The review identified no further discrepancy in the compared code.
Invalid parent names fail table construction before chain traversal.
The ledger now names the new fallback, typed value, modal and storage
cases. The row statuses and rungs still distinguish algorithm ownership
from replay of original tests. The narrow third audit belongs to the
coordinator.

### File-by-file mutation sweep

The default seed produced 997 mutations across 26 implementation files.
The initial run recorded 716 refusals and 281 survivors. I replayed the
survivors at the same source offsets with expanded tests. That refused
259 more, including two ticket-loop replays that exceeded the 15-second
limit on short loans. The old query arithmetic was a real boundary hazard.
A scalar reproducer trapped on all three arms. The fix computes the bound
in u64. The independent sweep also injects a synthetic length into the
query builder to check that it takes the capacity branch before copying.

I reran the tool on the changed codec. Its revised sample replaces the
old codec sample in mutation-sweep.tsv. Combining those 40 cases with
the results for the unchanged sources gives 975 refusals and 22 equivalent
survivors. Seven are edits to the policy test itself. The separate
mutation-survivors.tsv explains each one, plus the original codec equality
case marked initial-32 that fell out of the new sample. Sample numbers
count data rows from one in each file's line-sorted kmutate output.

The sweep counts include failing builds, traps, assertion failures and
replay timeouts. Only the 59 named Wasm mutations use the stricter
answer-mismatch gate. The sweep is a deterministic sample. It does not
exhaust the space of possible edits.

## Round 1 history

The following results describe the earlier revision. Its audited sample
matched Rust whenever the caller supplied enough memory. The second
round above covers the subsequently reported legacy defect.

## F1. Running from a different checkout

`check.sh` locates the crate relative to the script. It takes the tools,
Rust workspace, build directories and optional SDK selection from the
environment. Cargo's artifact messages identify the release libraries.
The adapter copies the Rust tree with Python and compares the original
test and dependent sources with the overlay before running them.

I launched the full check from outside the checkout with a fresh Cargo
target, `RUST_TREE` set and the lane variables unset. Separately I ran
`bash check.sh build` from a copy containing only the manifest, K files,
build scripts and C driver. No Rust source, generator or lane environment
was present in the copy. The joined K source was byte-identical to the
full check's source.

## F2. Reproducing the evidence

The reference workspace runs `rustc --version` and records its actual
output in `evidence.json`. This run used Rust 1.100.1 on macOS arm64.
The full check passed in 8 minutes 12 seconds with a fresh Cargo
target and an existing Laser cache. The auditor stopped the earlier
Linux run during its URL pass. Linux runtime remains unmeasured.

The URL pass now needs 24 batches for 23,823 records. Up to eight calls
share a test function. Each call compares the complete Rust answer and
returns the offending record's one-based position on mismatch. Two batch
workers run alongside the mutation and adapter checks. The evidence
counts only IDs in completed, passing batches and removes overlap with
the 242 focused tests. As a negative control I changed only the sixth
answer in a scratch batch of eight. Pilot returned `Ok(6)`, both compiled
arms returned 6, and the test command failed with 0/1 passed.

The other 138,684 behavioral records have results only from native,
forced sanitizer and Wasm replay. They confer no additional Pilot
coverage.

## F3. Mutations and missing boundaries

`oracle/audit.rs` adds 1,187 behavioral vectors. Removing that block
reproduces the previous vector file byte for byte. `oracle/mutate.py`
seeds all 22 audit changes alongside the previous 32. Each must build
with Lean and produce a genuine answer mismatch in Wasm. A compiler
failure, trap or capacity report cannot satisfy this gate. All 54 were
refused, including the 11 missed by the prior checks.

| Audit mutations | Distinguishing checks |
|---|---|
| m01, m02 | Decode %F4%90%80%80 and %ED%A0%80, adjacent valid scalars and malformed prefixes |
| m03, m04 | Compare the first protocol byte in a:b against x and search /p?sort&sort=2 for sort |
| m05a, m25 | Map two captures to id and omit a required mapping |
| m05b | Resolve dot, double dot, escaped dots and decoded slashes under /old-note/:old |
| m12 | Compare an empty static page domain with a populated one for literal and capturing redirects |
| m14, m15 | Reject xn/:old, duplicate rules, renamed overlapping captures and intersecting literal rules in either order |
| m13 | Compare ordered query keys q, qq and qqq in both insertion orders |
| m08 | Open valid shallow trees with 63 and 64 destinations, then reject 65 |
| m22, m23, m24, m26, m27 | Exercise all 128 ASCII bytes in path, query, fragment and component encoding |
| m06a, m06b, m07, m09, m10 | Check DEL, CR, unsigned overflow, mixed-case encoded dots and mixed-case HTTP schemes |

The redirect corpus grew from 25 to 82 records. All 82 run under
`laser test`, including refusal reason, detail and fix or the successful
status and URL. Together with the mutation and integration checks this
supports rung 3 for redirect. There is no claim of independent reapproval.

## F4. Runtime ownership

The audit confirmed runtime dispatch for all eleven URL functions and
redirect construction, resolution and rewrite. The integrated suites
exercise the generated K library. The ordered callback probe also checks
the caller-supplied rewrite pattern. Rust retains ABI conversions,
diagnostic interning, caller callbacks, stack edits guided by K actions,
row borrowing, const policy conversions and derive glue. The README
identifies those boundaries. No other row claims rung 3.

## F5. Compiler hazards

The audit found no silent compiler defect. The joined K digest is unchanged.
A repeat source scan found 273 distinct declarations, no duplicate names
and only the seven expected compiler intrinsics outside that set. There
are no eq_at calls, floating-point types, i64 slices, arenas or pools.
The Wasm tests retain the explicit one-MiB stack.

## F6. Accounting

All ten trial files have kind test. Four include implemented K algorithms.
The other six remain Rust fixtures, assertions and reports. Production
coverage is nine files and 3,553 lines. All 22 ledger counts match
`wc -l` at the Rust pin, totaling 6,452. The assignment counted a final
empty line in each file, totaling 6,474.

## F7. Workspace exhaustion

I reproduced the original failures before changing the drivers. With
1,048,576 copies of x, native location_of reported mismatch 1. Wasm
reported mismatch 1 for both canonical and location_of. Separate ABI
probes now check both operations at 300,000 and 1,048,576 bytes against
Rust on native, forced ASan/UBSan and Wasm. Each driver must demonstrate
a capacity retry and match all four answers. Wasm rebinds its views
after memory growth. No trap or answer mismatch is retried.

The Rust test adapter checks request sizes and reservations, starts with
a bounded allocation and stops growth at the ABI's u32 limit. The K
workspace still costs one word per byte plus intermediate allocations.
The four large probes exceed Pilot's fixed workspace and are reported
separately. Near-gigabyte requests remain untested.

## Round four update (compiler 3214567e)

This file answers the third audit as it stood. Round four changes three
answers above; research.md (round four) has the evidence.

- R10. The adapter no longer derives serde for `Reason`: overlay.py
  removes the derive and asserts that it did, and bridge.rs implements
  `Serialize` and `Deserialize` by converting K's reply (serde.lsrk,
  operations 93 to 97). A fourth skip-K seed, skip-k-reason-serde,
  requires the adapter's serde test to fail without K.
- R11. oracle/fuzz_model.rs compares `Routes::new`,
  `with_static_pages`, `observed` with path visits,
  `check_path_patterns`, `destination`, `location`, `validate` and
  Reason's serde paths with the unmodified crate on generated typed
  tables and values, a million cases each. It found four K defects,
  now fixed with tests. `model.rs` is `complete`.
- R12. A second route into the model.rs:638 panic, through
  `Routes::checked` validating a default context, is counted and not
  compared (4 of a million tables); K refuses those tables.
