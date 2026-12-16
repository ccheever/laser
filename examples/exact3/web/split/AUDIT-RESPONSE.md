# Response to the web split audit

The scope remains three partial implementations at rung 2, one replayed
test file at rung 1 and one untouched test at rung 0. The
[coverage table](coverage.csv) and [ownership table](README.md) identify
the Rust work. Keep Rust in production.

## G1 — isolated line separators in boot

The unchanged implementation agreed with the original Rust boot. The
audit exposed missing tests. Existing quoted strings also contained
angle brackets that independently forced the escape pass.

[The Rust harvest](oracle/policies.rs) now supplies five more boots.
Case 226 is E18, with U+2029 followed by U+0001, U+001F and DEL in
the runtime, no angle brackets and one route. It produces 557 bytes.
Cases 227 and 229 put U+2028 and U+2029 in a path. Case 230 puts
U+2028 in the runtime. Case 228 includes neighboring U+2027. Each
checks the full output and a one-byte-short destination. Mutation a4
changes the trigger byte from 226 to 227 and fails 226, 227, 229 and
230 on both native builds and Pilot. The [witness check](oracle/ranges.py)
requires completed tests with false results on all three arms. The
[boot comparison](oracle/boot_cases.rs) also exercises isolated separators
against the pinned function, including combinations with control bytes.

The a9 mutation used to reach the generated comparison. It now fails
test_web_split_shape_limits during replay. The test checks both valid
and invalid UTF-8 with and without a panel. The private subtraction
in a8 cannot underflow. Its [equivalence record](mutation-survivors.tsv)
pins the source and states the invariant. No check relies on the
compiler's printed interface hash to identify a changed program.

## G2 — stages after replay

The reviewer stopped during the Rust build. The replacement run of
`./check.sh` completed in 68 minutes and 17 seconds on this machine.
It exited zero. The [ledger](evidence.json) retains the underlying
exit codes. Six Rust harvest tests reproduced the inputs. All 276
cases passed on the four execution targets, with eight direct wasm ABI
checks. All 16 original split tests, both million-case subject tests
and 40 SDUI cases passed. The five publications matched over 52 files
and 833,455 bytes. Each of 22 bindings had both an early-return witness
and a rejected Rust substitution.

The full web comparison was 1,041 passed, 43 failed and 250 ignored
on both sides. The names of the failing tests, the 23 failing targets
and the cleaned panic messages matched. The routes dependent had 86
passes, five failures and 21 ignored on both sides. Cold-scroll still
failed before building in both runs.

The gate compares web, routes and cold-scroll with local stock Rust,
including each failed
test name and target with multiplicity, suite counts, pass, fail and
ignore totals and exit status. It rejects a build failure, an empty
suite or a truncated failure list. Each raw suite still has its own
exit status. The comparison does not grant rung 3.

The first full run finished all nine executable mutations and
re-harvested the Rust vectors. Then the earlier ten-group join failed
native verification. It reported 208 diagnostics, including unknown
web_events_put and web_hooks_actions. Adding events and hooks exposed
187 diagnostics for missing WebControlsState and related controls
functions. The [join list](oracle/joined.py) now includes all three
owners in the lead's order. The next run rechecked the executable
witnesses by input hash. They also matched a clean K-only export.

Before the next merge, the 13-group build exported 581 functions
on each target. After merging the new peer sources I reran
`python3 -B oracle/joined.py` in fresh scratch. The result was 599 exports
and 189 embed calls. Both builds include 21 split exports. The standalone
production, script, test and provider hashes were unchanged.

The [binding checks](oracle/skip.py) require an early return to break
a real consumer and the restored call to pass. Replacing a completed
K result must also break that consumer. For each binding separately,
the [substitution control](oracle/substitute.py) runs the poisoned K
path on disposable state and returns the pinned Rust answer at the
enclosing adapter instead. The consumer must now pass, so this adapter
fails the requirement that a poisoned answer break the test. An explicit
document splice and runtime writer cover two internal calls. The extra
eligibility provider accounts for the two admission-only cases.

[Adapter limits](oracle/adapter_limits.rs) exercise a parent cycle on
a compiled plan. The adapter now propagates error -3. It used to panic
during unsigned conversion and the Rust traversal would not terminate.
This is a defensive extension for a malformed plan. The test also checks
growth across 2^31 up to u32::MAX, exhaustion and a real retry. Inputs
larger than a single binding remain an integration gap.

The shared library reader now checks the module count and opening
header in K just before each parse, preserving the order of diagnostics.
Oxc and mutable host publication remain in the [three partial rows](coverage.csv).
All nine vendored files are checked against the newest base by content.

### Sampled edits

The first arms sample accepted four changes. [Three new tests](oracle/arm_guards.lsrk)
check the missing and present routeTop binding, every short buffer
and exact fit for an arm stub, and every truncated prefix of a minimal
library plus the complete function. The fourth edit changes byte
equality to inequality at line 13. The opening quote now forces the
escape pass on every JSON string. This preserves all bytes and capacity
results. It differs from a4, which suppresses a required pass.

Repeating the same seed on arms refused 39 changes, including all
three guards. Only the extra pass survived. The collector matched the
two passing SHA-256 values to the original and that exact substitution.
The sampler counts compiler refusals as well as behavioral ones.
The nine explicit executable witnesses are independent of that sample.

All 40 document changes failed the 88-case file replay, with zero
timeouts. No mutant needed the second stage. Three new arms tests
changed the full baseline while this sample ran. I compared the staged
file replay byte for byte and checked the script, provider and input
hashes. The retained record includes the earlier full baseline hash
and the digest of the exact staged document replay.

The [sampler](oracle/audit.sh) uses two jobs and up to 40 faults per
changed file. It tries just the file's fixed replay first. Only a passing
copy runs the full replay. [Content keys](oracle/fingerprint.py) cover
the compiler, staged dependencies, vendored source, scripts, production
source and replay cases. Earlier results for the other seven files are
historical. In the clean export, unchanged inputs scheduled no sweeps.
Separate changes to the compiler pin, replay script, test source, shared
file map or vendored JSON source each invalidated both current samples.
The nine refusals on 335a4d45 do not count as measurements
on 3214567e. The next sections describe the earlier audit checkpoints.

## F1 — clean checkout and base snapshot

The original gate stopped at
`AssertionError: (PosixPath('vendor/base/006/ascii.lsrk'), '007')`.
All nine inputs were byte-identical across these snapshots. Refreshed
them from 007. [Staging](oracle/check.py) compares each file with the
latest snapshot by content. It accepts identical files under a newer
number and refuses changed bytes. [Peer staging](oracle/siblings.py)
reads the current same-crate owners, including pages, directly. The
surface helpers now extend to the next top-level definition even when a
body contains a blank line.

A clean Git export with a new cache, no Rust tree configured and no lane
root passed `./check.sh k`. The script takes tools and output paths from
the environment. For the full gate, export RUST_TREE at the Exact3 pin
and run `./check.sh`. All generated replay inputs are in this directory.

## F2 — three accepted mutations

[The mutation checks](oracle/ranges.py) edit the staged source and run
only the corresponding family of Rust answers. Each witness must compile,
finish on all three arms and return false on each. An execution trap,
fuel exhaustion, entry error or compiler refusal cannot serve as a witness.

| Fault | Inputs on either side | First failed replay |
|---|---|---|
| m2, fail to follow fallback 1 to root | Root stays at 0. With two absent parents and flags [0,1], route 1 visits [1,0]. | chain 165 |
| m3, admit one document in forced-count mode | One [0,0,0] row fails in 177. Two rows pass in 179. | admitted 177 |
| m4, remove the greater-than escape trigger | The auditor's runtime `--><!---->` and pair `("-->","a->--x>-->")` emit 572 bytes. Standalone `-->` and `->` paths distinguish the closing sequence. | boot 221 |

The other direct checks restore the empty-tab bug and omit the final
template, import and byte. Their witnesses are tab 217, census 122,
boot 85 and runtime 0. The mutation records in [evidence](evidence.json)
include each changed unit's SHA-256 and the failing cases.

## F3 — Rust answers for the policy decisions

[The added Rust test](oracle/policies.rs) runs the original private
chain, shares, admitted and tab_panel_active_expr on four compiled
plans, including STACK from the assigned test. It passes an empty
expression through a real Scope. The pinned functions supply the expected
values, including the forced count and written-notfound paths. A fresh
harvest must equal the committed vectors. It contributes 12 chains,
38 admission decisions, four tab expressions, three sets of route rows
and five additional boots. K now derives static page flags through the
pages owner's predicate from the render policy and pages bytes.

## F4 — empty expression

Added the case first. The reduced run had three passes and one failure.
`test_web_split_empty_tab` returned false in Pilot and both native builds.
Removing the length guard exposed the same incorrect expectation in the
old shape test. Together the two tests check 108 bytes on a panel, failure at 107 bytes
of capacity and zero with the panel flag off. The committed Rust vector
also checks all bytes. The million-case native tab comparison covers
invalid UTF-8, capacity failure, no panel and empty and nonempty text.

## F5 — build diagnostics

The compiler log's interface hash cannot identify the source of a
mutation. The harness hashes the actual staged K unit, each implementation
file and the seven mutated units. It checks completed test entries and
observable results. No compiler change was made. The independent audit's
missing compiler notes and misleading log remain outside this group.

## F6 — growth of census and publication work

The K implementation now heapsorts indexes in place and searches the
sorted template keys by binary search. It also uses heapsort for route
groups and integrity paths. Original position breaks ties. The census
retains the last duplicate. A conflicting route stays excluded even
if its final value agrees with the first. [Order tests](oracle/order.lsrk)
exercise duplicates, conflicts, absent keys, end slots and omission.
The publisher reuses the caller's pair table for temporary path spans.

Run `./check.sh bench` for the loader and descending-key census.
At 40,000 templates and 40,000 documents the K median fell from 4,080 ms
to 27.61 ms at the audit checkpoint. The shared-type rerun took
32.78 ms. Each comparison retained five pairs. Every output matched
the Rust BTreeMap and serde_json implementation byte for byte. See
[before](scale-before.json), [after](scale.json) and the [study](research.md)
for raw pairs, variation and memory costs. The group and path changes
have correctness tests only. The loader remains slower than Rust.

## Additional mutation sampling

The fresh sample used seed 7 and eight changes in each of arms, census,
documents and publication. The first pass found four more survivors.
The new tests exercise both sides of each guard.

| Mutated condition | New check |
|---|---|
| arms 211, ignore failed fact validation | arm_shapes checks invalid UTF-8, an incomplete name and valid empty facts |
| census 83, ignore the URL capacity check | census_capacity tries every smaller destination and an exact fit |
| publication 88, skip module span validation | publication_spans checks invalid name and module text, a truncated module and the valid original |
| publication 132, reject end equal to document length | document compares the three output bytes at exact end and rejects an overrun, zero length and a reversed range |

The sampler reported only the operator on line 132. Inspecting its staged
copy showed `end>=html.len`. The split and census checks also test status
codes. The first dynamic capacity loop failed Lean certification on the
wasm test program. [The bounded rewrite](oracle/boundaries.lsrk) keeps
all the same capacities and the exact fit.

Each affected sample was repeated with the same seed. The line, source,
operator and replacement matched the original sample. All 32 fresh changes
were refused. The unchanged initializer, library, runtime and selector
retain 12 refusals at 335a4d45, with [signatures](oracle/retained.json)
checked before reuse. Four range edits across both samples made invalid
syntax. A refusal from the sampler alone does not prove a failed assertion.
There were no surviving changes in that sample. This sampling leaves untested changes.

## Gate on 3214567e

The initial full run included the four surviving changes above. The repeat
runs used `./oracle/audit.sh` for the affected files and `./check.sh verify`
for the expanded replay. The two builds had identical production K,
production wasm and seven targeted mutation reports. A clean Git export
also passed the earlier 254-case K-only run. The
[collector](oracle/report.py) checks the production source hashes, replay
hash, counts, pin and harvest before combining staged results. It preserves
integration failures. See the [handoff](REPORT.md) for the totals, including
the failed Rust runs.


## Follow-up on shared types

The file-map and plan-view changes triggered new samples for files.lsrk
and selector.lsrk only. The file-map sample refused eight changes.
The first selector run accepted four. Direct router tests check each
instruction and operand in the projection at line 108. A depth-one item
case exercises the seed at line 117 and then changes the enclosing
region kind to check the guard at line 121. The repeated sample rejected
all three. The remaining change at line 31 rejects a start equal to the
buffer length. An empty body already returns zero without a write. For
any positive size the next guard already rejects it.

The sampler gives no column number. Checking the staged source distinguished
the start check from the size check. The [equivalence record](mutation-survivors.tsv)
names the predicate and pins the source. The collector also verifies the
hash of each passing copy against the actual replacement. Swapping the
other comparison on the same line would yield a different hash.
The intermediate sweep finished the eight cases but its shell exited
127 after the script was edited during execution. The full gate repeated the sweep. The two passing hashes matched
the unmodified source and the one equivalent change. Seven mutations
were refused and none timed out. That ledger had 56 refusals, including
eight on files.lsrk, and one documented equivalent. Nine refusals date
from 335a4d45. All other results are on 3214567e.


The first combined run completed all suites but the wrapper treated
kmutate's survivor exit as an execution error before the collector could
verify equivalence. The wrapper now checks that exit against the full
sample and passing source hashes. Negative checks refused a mutation
of the size comparison on the same line, an unexpected survivor, a
timeout, a truncated sample and a missing passing hash. The full gate
remains red on the Rust suites. No sampled failure is removed from
the comparison to make a row complete.

The corrected `./oracle/audit.sh selector` returned zero. Its eight
rows matched the full run apart from elapsed seconds, and both passing
source hashes were identical. Running `python3 -B oracle/report.py`
on these results and the completed stages returned one. The joined
build record and all adapter and reference suite records matched the
full run exactly. That run retained all seven failed
suite invocations and records the equivalent change separately.
