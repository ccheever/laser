# Location audit response

## Round 2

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
