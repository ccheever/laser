# Independent audit response

The latest review confirmed the four coverage rows and found gaps in
selection testing, component lookup cost and mutation evidence. All
three sources remain partial at rung 2. Six of ten assigned integration
cases enter K, so the test file stays untouched at rung 0. No row
claims to replace Rust checking, lowering, evaluation, source loading
or query JSON assembly.

## F1 · Qualified names and guard coverage

[The Rust harvest](oracle/harvest_why.rs) now asks why_json about
`Rootxdoubled`, `api-ep`, four other new queries and the original
dot and slash cases. All three query modes get those six new inputs.
[The generator](oracle/generated.rs) includes x, hyphen and arbitrary
ASCII separators in addition to the earlier cases. The new vectors
refuse the reviewer's `!=46` to `==47` substitution on four names.
The bare-name mutation fails on `.double`. Three credit vectors near
u32::MAX also make the wrapping-addition fault observable at the
exported boundary.

| Reviewer edit | Check in the module replay |
|---|---|
| r1 · incorrect UTF-8 replacement byte | `test_cli_span_members` |
| r2 · retain a trailing slash or dot | `test_cli_path_boundaries` checks the trimmed and internal separators |
| r3 · prefix can be a shorter component | `/app` versus `/apple/x` and the reverse |
| r4 · omit the last heap child | Sorted declaration IDs including ties |
| r5 · bare mode accepts a member | New bare-mode Rust vector |
| r6 · reject the last valid lease | `test_cli_publication_lease` |
| r7 · wrapping route credit | u32::MAX plus one versus the last sum before overflow |
| r8 · allow every separator except slash | Member and API vectors plus generated comparisons |

[Explicit controls](oracle/values_mutations.py) mutate the isolated
stage, including the three imported provider lines. The shared sources
in the checkout stay unchanged. Both relative-root examples
failed on the original code. The fix and the additional empty-root
case are covered by [K tests](oracle/provenance_test.lsrk) and a
million comparisons against Rust Path on POSIX byte loans.

## F2 · One index per side per query

[The adapter](oracle/adapter/links.rs) constructs a provider index and
an injector index. [K](provenance_pass.lsrk) emits all component IDs
in spelling order, preserving declarations and repeats. Each lookup
converts just the returned range. Blast propagation shares the injector
index. There is no per-lookup arena construction or declaration-sized
output buffer.

The [growth check](oracle/provenance_cases.rs) uses the same adapter
source and the original map construction loop. At 1,000, 4,000 and
16,000 components, the instrumented build count stayed at two. At
16,000 it compared 5,278,358 returned names across 32,000 queries in
both directions. The measured K path including conversion took 329 ms
on this Linux host. The original audit used a different machine and
one direction. [Research notes](research.md) give the sample design.

## F3 · Compiler-specific mutation results

[The cache key](oracle/audit.py) now includes the compiler pin and
also checks the stored pin independently. It covers the actual joined
test program and selected vector inputs, imported siblings, vendor
files and replay scripts. Changing the pin invalidated all 17 keys in
a separate scratch check. Altering links.lsrk, its tests, a link
vector, the byte comparison import, the numeric vendor, the runner
or the Wasm test script also invalidated the links result.

The previous ledger had 15 older compiler entries. All 15
were rerun locally, including links and matches. The edited provenance
module was also swept. For seams, the existing 3214567e result was
kept after verifying its original hash against the unchanged K, tests
and imports. Its original digest is retained alongside the new key.
All [17 records](oracle/retained.json) now refer to 3214567e. The
final sweeps refused 673 of 680 edits with no timeout. The
[survivor ledger](mutation-survivors.tsv) explains each equivalent
edit. The fast stage tests the module's vectors under checked Wasm.
The slower command tests remaining changes on the three arms and
runs the additional payload checks where applicable. Each sweep uses
two jobs and 40 faults. Targeted results also require the same pin,
replay and edit.

## Other checks and limits

The vendored numeric records now include NumAction. All six base
files match snapshot 007. The adapter caps geometric growth at the
maximum u32 loan length and tests the final growth step without a
multi-gigabyte allocation. Large aggregate values still require a
representable loan. No multi-gigabyte allocation was tested.

The Cargo comparison preserves both exits, named failures and panic
locations. Equal failures can pass the parity gate and still exclude
rung 3. For each binding reached by the focused suite, the control
runs the equivalent test from the stock executable. A Rust-only
success must fail the same K return requirement as the adapted test.
The independent omission controls still require an actual failing
test after skipping a binding.

## Verification on 3214567e

The [evidence](evidence.json) keeps the full run separate from the
earlier review below. Rust 1.100.1 regenerated all 1,067 vectors.
The K-only run with RUST_TREE unset passed 1,099 three-arm tests,
1,067 Wasm comparisons and 20 shared Wasm tests.
A million generated rounds matched, including 32,259 short writes.
All 50 binding skips, ten changed answers and 64 targeted mutations
were refused. The [targeted ledger](oracle/targeted.json) gives the
failing tests and preserves the hashes from before both runners
staged the six base files under identical paths. A clean stage
validated all 64 entries and all 17 sweep keys.

The full check exited zero. Cargo exited 101 in both runs. Each
passed 2,275 Contract tests, failed the same 116 at the same panic
locations and ignored four. Only the measured write time in
forma_rows_check differed in the first panic messages. All ten
assigned cases, the inline transaction, ProductPicker and the 19
dependent cases passed. The two test trees matched the pin byte
for byte. The baseline failures still block rung 3.

Fifteen isolated successes reached all 31 bindings observed by
the adapted suite. The return checks rejected 31 Rust-only bypasses.
Each of 31 omissions failed its original test. Seven changed outputs
were caught, covering three diagnostic IDs, a file, a provider list,
a route owner and a slug. The other 19 bindings have differential
coverage only. The repository gate completed in 23.89 seconds with
22 of 22 caps cases, issue formatting and reference checks passing.

## Earlier independent review on update 5

### F1 · Same-bucket route keys

The private table compares the full key. The old corpus never made the
last byte decisive. I added the reviewer's `/p/:slug` fixture to
[the Rust harvest](oracle/harvest_pages.rs). The pinned compiler admits
`ek` and `e0` together. Adding either `EK` or `E0` produces
`route-pages-duplicate`. The six new claims also check the existing
owner on a collision with a different route.

I replayed the expanded route tests with the final-byte comparison
removed. The seeded edit passed 191 of 192 checks and failed
`test_cli_page_claims`. Restoring the comparison passed all 192.
The final run, including the first-byte test, passed 192/193 under
`mutant_claim_last_byte` and 193/193 on the unchanged module.
Canonical paths begin with a slash, so `mutant_claim_first_byte` has a
separate private-state test with a corrupted stored first byte.
[The generator](oracle/generated.rs) also chooses equal-length pairs
by bucket and compares six successive claims with Rust canonicalization,
ICU folding and a map indexed by the whole key. The bucket hash only
selects inputs. A hit on the earlier entry has to traverse the chain.

### F2 · Runtime calls in the adapted suite

[The suite harness](oracle/suites.py) still runs both unmodified test
suites with the same Cargo arguments. Equal failed names cannot show
that a test exercised the adapter. [Runtime instrumentation](oracle/runtime.py)
now records each binding only after its FFI call returns a successful
status. The full run and every focused process have fresh directories.
The controls reuse the executables printed by Cargo. Each exact test
must pass on stock and adapted runs, pass in isolation and record the
required K returns. Every isolated return must also appear in the
full adapted run.

For each binding reached by these tests a second process returns a
marked error before that call. The control requires the specific
omission marker, one failed test, nonzero exit and no success record
for the omitted binding. The separate differential control returns
a default value from each generated binding in turn and requires a
comparison panic. Neither control changes the reference tests.

### F3 · Repository gate

`./check.sh gate` runs `npm run check` at the checkout root with
offline npm settings. The default check runs it after the suites,
including when Cargo reports failing tests. The `repository_gate`
entry stores the command, working directory, exit status and output
tail. Missing the success message or a nonzero exit fails the check.
The full output stays in `$CARGO_TARGET_DIR/assertions/repository_gate.log`.

### Dependencies and further work

All six base files match snapshot 006. The four older core evaluator
files were refreshed. Their joined declarations were unchanged.
The committed Debug ranges are compared with the pinned Rust table.
`./check.sh k` builds directly from committed K and replays the
committed corpus without consulting a Rust source tree.

K now checks bare, member and API names and collects distinct sorted
references from tagged expression events. The CLI uses the lowerer's
K selector for pure route pages. Rust still supplies the syntax walk,
source graph, query JSON, checked expression lowering, VM and route
table. Scenario wrappers still require Rust analysis, compilation and
recomputation. A directly invoked syntax formatter and other driver
tests prevent complete K replay of the test file. See the [provider
probes](repro/README.md) for the interface checks.

### Update 5 results at independent audit

These results describe compiler 91ed8193. The [shared CLI study](research.md)
and [evidence](evidence.json) cover the subsequent storage and integration changes.

Rust 1.100.1 reproduced all 917 vectors with the reference at
fa6a2bcc. Native optimized, ASan/UBSan and Pilot agreed on 924/924
checks. Wasm matched 917/917. The Rust-free K phase also passed.
Lean approved 1,349 of 1,950 sites in verification, 1,816 of 2,783 in
the native release build and 1,816 of 2,783 in Wasm.

The generated comparison matched 1,000,000 rounds, including 32,259
short writes. The check caught all 34 differential binding skips and
39 targeted mutations. Across 12 K implementations, kmutate caught
477/480 edits with zero timeouts. [Three survivors](mutation-survivors.tsv)
are equivalent at those branches. The repository gate passed.

The full adapted Cargo run recorded successful returns from 21 K
bindings. Seven passing tests covered all 21. Omitting each binding
in turn caused its test to fail. The remaining 13 exports have
differential controls only.

**The full check failed at audit time.** Both Cargo runs exited 101 with 2,275
Contract passes, 116 failures and four ignored. All failure names and
panic locations matched. Both passed all ten assigned cases, the
inline transaction test, ProductPicker and all 19 exact-agent-mcp
tests. The first observed stock panic reported a `regions.container`
table refusal in `alert_parts.rs` at line 38. The observations do
not establish a common cause for all failures.
