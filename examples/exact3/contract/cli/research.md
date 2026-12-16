# Contract CLI research

## Scope and dependencies

The render group consumes base UTF-8 scalar decoding, validation,
comparison, whitespace and decimal output. After the merge at 9a723f226
the vendor tree includes 718 K sources from the 21 direct Exact3
dependencies, with their published schemas unchanged. None of those
21 crates is needed by these two files. No local Exact3 stand-in is
needed. The K render build uses [base snapshot 005](vendor/base/)
unchanged. Only fields, text and number enter the renderer.
Moving from 002 to 003 replaced cli_white with base_whitespace. Support code specific to Rust here
includes byte-to-scalar column conversion, Unix path comparison,
ordered hash slots, three-line anchoring and grow-and-retry output.
No dependency's test or coverage result transfers to this crate.

## Measurement rule

Measure the release implementations of diagnostic rendering on the
same preloaded UTF-8 inputs. Verify all output bytes before timing,
alternate order in each pair and keep the raw nanoseconds. Compare
cumulative allocation requests as a memory baseline. No performance
gate or shipping replacement follows from these samples.

## First slice

The pinned Rust release library and the original private quoted body
provided the first 78 answers in oracle/vectors.tsv. The harness executes
both inline tests with their calls redirected to record the arguments.
It also extracts the refused overlay from tests/it/unsaved.rs. K owns
selection between overlay and disk, line splitting, Unicode trimming,
column conversion, clipping, sizing and byte publication. The caller
owns the output loan. The private quoted helper uses a bounded pad and
decimal scratch. The shared CliSpan declaration imports directly.

All three arms matched the answers. Lean initially rejected the
nested output loop, including the arithmetic upper bound. Factoring
byte writes and binding the window limit let the build pass. An early
mutation to CR removal was invisible because trim_end removes that
same trailing CR. Mutating LF recognition changes the selected line.
Another mutation showed that testing only the terminal result missed
an unnecessary overlay lookup at line zero. Test the request first.

The first [nine pairs](oracle/bench-002.csv) use 2,000 quoted strings each
after a warmup on each arm. Median batch times were 1.884 ms Rust and
13.111 ms K. The metered Rust allocator saw 28,000 calls requesting
9,998,000 bytes for Rust and 2,000 requesting 426,000 bytes for K's
returned String copies. K also uses a 1,024-byte stack loan. The meter
counts cumulative Rust requests including growth, excludes C and stack
memory, and adds unequal overhead. This is a shared-host baseline only.
K decodes the text repeatedly and pays boundary and validation costs.
The result favors keeping Rust in production.

## Ordered diagnostic selection

K validates nine-word diagnostic keys, hashes their coordinates and
UTF-8 text, compares Unix path components and returns a stable list
of original indices. No payload reconstruction is needed. A retained
exemption consumes a position. A rejected ordinary key cannot become
exempt later because its id is part of the key. Skipping it before
the lookup therefore preserves the observable order. The first fourteen
Rust batches matched with the smallest full-size slot loans. One
additional test covers malformed rows, invalid text, bad ranges and
capacity refusals. The slots and output remain private on refusal.
All eleven cap mutations failed replay. Windows path semantics have
no evidence. Native record imports let this module and the excerpt
module consume shared types without a source join.

## Unified diffs

K indexes inclusive lines so removing the final LF is visible. Trim the
matching prefix before the suffix. Index only the remaining right-hand
windows of three lines. Inserting in reverse puts the earliest position
at the front of each hash bucket. Each probe checks the actual bytes
of the three lines. Their LF terminators make the boundaries unique.
The two cursors advance monotonically, allowing K to drop bucket entries
before the right cursor. Unequal keys colliding in a bucket can still
require long scans. This implementation trades Rust's ordered tree for
bounded scratch and does not guarantee its worst-case search cost.

For line counts A and B reserve A+B+2 offsets, 2B bucket and link
words and four words per change. Each nonterminal change is followed
by at least three matching lines, so reserve 1+floor(min(A,B)/3)
changes. Reuse scratch when retrying the output. The writer merges
changes with gaps of at most six lines and emits exact context, hunk
numbers, path bytes and missing-newline markers. It counts through a
short write. No prefix is public until the whole result fits. Capacity
uses u64 before narrowing. A scalar test covers both sides of the
u32 maximum without allocating a multi-gigabyte array.

Removing prefix matching initially survived. All then-current repeated
lines could be matched from either end. Cases deleting and inserting
one of two identical lines now reject that mutation. Tests also vary
the two ends of the six-line hunk rule and the earliest matching anchor.
The native sweep compares all ordered pairs of documents up to seven
lines over two line tokens, one ending in LF and the other in CRLF.

## What was measured

The vector generator links the unmodified release library. It copies
the binary-only diff module and widens visibility for the private
quoted helper in a scratch copy. It executes the five source tests
with call capture, extracts both diff fixtures from tests/it/fmt.rs,
and compiles the two refused overlays from tests/it/unsaved.rs with
CompileSession. Absolute file prefixes are dropped on the latter
two diagnostic lists after checking their suffixes. The generator
also samples boundary and seeded inputs. TSV fields use hex for
bytes and a dash for the empty byte string. Index words are little
endian. Each regeneration must match the committed bytes.

Of 178 vectors, 53 cover quoted lines, 27 file excerpts, 17 ordered
diagnostic lists and 81 diffs. The K-only cases check request order,
malformed rows and text, exact capacity, overflow and retries. The
synchronous excerpt API has no cancellation operation. A failed disk
read and invalid disk UTF-8 both end with empty output. A malformed
overlay is outside the Rust String domain and is refused at the K
boundary. The Unix sweep includes paths with non-UTF-8 suffixes. It
also puts every Unicode scalar after a tab and compares exact output
with a destination sized to the Rust answer. The sweeps are native
only. They supplement the three-arm and Wasm vector comparisons.

The [003 samples](oracle/bench-003.csv) use the same release workload
and allocator. Median batch times were 2.057 ms Rust and 15.053 ms K,
a 7.32-fold slowdown by ratio of medians. Allocation counts and bytes
were unchanged from 002. Neither run isolates CPU contention. The
allocator counter cannot show peak live bytes. This benchmark does
not measure reading, capping, diffing or an entire build.

## Assembly and evidence limits

Native modules import only the needed sibling declarations. Functions
on records stay local to the implementing module. The Wasm driver
joins the frozen schema and the six implementation and base modules
in a fixed order, checks for name collisions, exports four functions
and drives them with exact output capacities in Node. This establishes
the freestanding renderer only. The CLI itself uses OS facilities.

The integration driver builds generated Rust bindings into one external
rlib. In a scratch copy it replaces the two production bodies, appends
the original inline tests byte for byte and leaves integration tests,
Cargo manifests and the lockfile unchanged. The adapter runs K at each
call. It implements neither comparison nor formatting. Both arms use a
fresh local Git index for archive checkouts and the same test command.
The dependent is exact-agent-mcp. A first adapted run found that
rustdoc also needed the binding search path. The corrected driver
passes that path to rustdoc as well as rustc.

## Compiler behavior

Three front-end issues affected the shared interface. A duplicate
CliRow passed a standalone check and failed on import. The store
header now uses CliStoreRow. The C backend rejected the field name
inline, so CliAppParams uses inline_bit. On the initial pin, importing a function that
took CliSpan failed with LSR0203. The public calls take scalar
coordinates and form a checked view locally. Shared record imports
let excerpt, cap and diff avoid a native source join.

In a small compiler reproducer a cast in the range end fails the Lean
cutpoint gate. Binding the cast before the loop builds with one residual.
The arithmetic upper bound from an earlier failed writer built when
isolated. That larger failure cannot be attributed to addition alone.
The lane's BLOCKERS.md supplies the small files and exact output.

On switching snapshots, a trim mutation deleted the only use of
base_whitespace and failed to compile with LSR0202. This was a bad
mutation. It earned no credit. Keeping the call and allowing only
ASCII space to trim caused 11 of the 81 excerpt checks to fail. The
full run was restarted with the corrected mutation.

## Replay and integration on dc92ac9b

| Module | Local sites approved | Residual | Three-arm tests | Rust vectors |
|---|---:|---:|---:|---:|
| excerpt | 39 | 28 | 81 | 80 |
| cap | 36 | 52 | 17 | 16 |
| diff | 73 | 100 | 79 | 77 |
| Total | 148 | 180 | 177 | 173 |

These are local verify counts. The linked native builds include
dependencies and overlap. The joined Wasm build includes dependencies
once and had 356 approved sites and 348 residual. Every residual stays
guarded. Passing the Lean gate does not prove equivalence or termination.

The initial unmodified Contract run failed 116 tests. In the first
full comparison using 002, stock passed 2,273, failed 118 and ignored
4. The adapter passed 2,274, failed 117 and ignored 4. Every adapter
failure also appeared in stock. The stock-only failure was inotify
initialization during interrupted publication, with OS error 24.
The CPU-time check of a design write also varied across runs. Its
measured closure calls exact_forma and contract_lower outside these
renderers. There are also reproducible application failures such as a
`regions.container` table refusal at tests/it/alert_parts.rs:38. We
kept the original test command, assertions and time limits. No failure
gets a waiver. The comparison at 8c10da04 preserves the failure names.

There are eight direct fmt tests and two unsaved tests. The other
18 under fmt come from contract/tests/origin_collections.rs outside
this package. The two bodies changed in the scratch copy keep their
five inline tests intact. The direct cases include end-to-end parsing,
publication, symbol and flag handling. Only the renderer inputs were
captured here. Both test files remain at rung 0 pending edits, session,
driver, command and their dependencies. The other 368 paths are
assigned in [GROUPS.tsv](GROUPS.tsv) to 47 coordinator groups. Those
implementations are absent at 9a723f226. Their rows stay at rung 0.

The first 003 comparison passed 2,272 Contract cases on stock and
2,273 with K. There were 119 and 118 failures respectively and 4
ignored on each side. The two sides passed 19/19 MCP cases, 5/5
inline cases and 28/28 fmt and unsaved cases. Stock alone exceeded
the design-write and B2 growth budgets. The adapter alone exceeded
the 4x growth budget at tests/growth.rs:104. The recorded output
was `250 uses took 1.472652603s and 1000 took 6.989392915s: 4.7x for 4x the uses`.
The growth tests compile valid applications and compare CPU times.
The failures varied between runs. This observation does not rule
out a regression.

Both failed tests/it/gallery.rs:296 because the driver put TMPDIR
under Cargo's target directory. The test deliberately uses the path
component `target` to distinguish a build cache from a source tree.
It got `the gallery can't reach the app's packages from here` where
it expected `never among sources`. This was a harness error.

## Corrected comparison on dc92ac9b

After moving the integration fixtures to a sibling of the Cargo target
directory, I reran the integration stage against the same three native
archives. Rungs 1 and 2 in commit 1ccecc2a came from
the preceding full check. Rung 3 records the two complete reruns.
The gallery, timing and file-watcher cases passed on both sides.
The final failing test names are identical to the first stock baseline.

| Suite | Passed | Failed | Ignored |
|---|---:|---:|---:|
| Contract stock | 2,275 | 116 | 4 |
| Contract with two K-backed modules | 2,275 | 116 | 4 |
| exact-agent-mcp stock | 19 | 0 | 0 |
| exact-agent-mcp with the adapter | 19 | 0 | 0 |

Both sides passed the same 5 inline tests and 28 fmt/unsaved tests.
Cargo reported failures in it (108), llp1248_wave1 (1), pages (1),
ported (2) and vnext (4). These counts explain the nonzero exit.
Matching failure names cannot establish equivalence for failing cases.
The renderers passed 177 three-arm cases and all 173 Wasm vectors.
The checks refused 19 excerpt mutations, 15 cap mutations and 21 diff
mutations with actual failing test cases. Thus 2 files (297 Rust
lines) reach rung 2. The remaining 370 files (168,225 lines) stay at
rung 0. No row reaches rung 3. Keep the shipping Rust implementation.

## Compiler 378c10b8 and base 004

The pin changed at the end of the earlier comparison. The driver now
reads the live compiler and reference pins, records rustc --version
and checks it against rust-toolchain.toml. The compiler now diagnoses
unknown calls. The three unchecked invariants in the shared findings
were in vendored route/codec, route/index and route/table. None is
in the renderer's import graph. At 57ddbe47c the upstream files use
true loops and explicit break conditions in all three locations.
The updated vendor tree includes those corrections unchanged.

The first automatic mutation sample exposed gaps in two modules. A test
that omitted ID byte comparison still passed. Using the distinct
six-byte IDs syntax and syntaz in a two-slot table forces the same
initial bucket and exposes the omission. The first diff sample missed
three-line anchors exactly at a search bound and an over-allocation
when the right side is shorter. Four more Rust vectors put the only
matching three-line run on either side of the change. The retry test
now supplies just nine words to delete three lines. The required
storage is observable even when a larger loan would give correct text.

A change to the cap probe's wrap condition caused a 90-second timeout.
This earned no refusal credit. The K table can contain at most i items
when testing input i, so i+1 probes suffice to find an empty slot or a
matching key. A bounded loop expresses this invariant directly. The
specific wrap mutation now fails a behavioral test. The additional
named mutations cover both search directions and the 140-scalar edge.
The [survivor table](mutation-survivors.tsv) explains equivalent changes
in the fixed sample. Only the sampled faults were tried. Passing these
checks does not establish that all possible faults are detected.

The [004 samples](oracle/bench-004.csv) gave 4.183 ms for Rust and 22.744 ms
for K, a ratio of 5.44 by batch medians. The same 28,000 and 2,000 Rust
allocation calls requested 9,998,000 and 426,000 bytes respectively.
Compare the two arms within a run. Load on the shared machine changed
between samples and between compiler versions.

## Base 005

The previous process stopped during reject_three on a scratch copy.
I rebuilt from the committed sources with the new published base and
route files. The Rust vector generator again emitted exactly the 178
committed rows. The update replaces UTF-8 tables and whitespace lookup
in base/text. No render file uses a platform math function.

I compiled the same benchmark driver against a separate copy of the
release archive and generated binding from this run. The nine [raw
pairs](oracle/bench-005-378c.csv) had medians of 16.054 ms for Rust and 108.080 ms
for K, a ratio of 6.73. The Rust allocator counts stayed at 28,000 calls
for 9,998,000 bytes and 2,000 for 426,000 bytes respectively. Shared-host
load was high. These wall-clock samples cannot isolate the effect of
the snapshot change.

| Module on 378c10b8 | Local sites approved | Residual | Three-arm tests | Rust vectors |
|---|---:|---:|---:|---:|
| excerpt | 39 | 28 | 81 | 80 |
| cap | 40 | 49 | 18 | 17 |
| diff | 73 | 100 | 83 | 81 |
| Total | 152 | 177 | 182 | 178 |

The freestanding Wasm binary grew from 16,874 bytes with 004 to
58,297 bytes with 005. It now includes the base Unicode classification
tables used for trimming. The joined build had 376 approved and 357
residual sites. All 178 vectors matched on Wasm. The full scalar sweep,
65,025 short document pairs and 19,600 path pairs matched Rust on native.

## Compiler 2f0700f0

A compiler rollout during the first 005 mutation run invalidated that
run. I stopped it before integration and started again on the current
pin. The earlier Wasm measurement used 378c10b8. On 2f0700f0 the binary
is 58,298 bytes. Lean counts, native test counts and the Wasm comparison
were unchanged. The new [release samples](oracle/bench.csv) gave
14.214 ms Rust and 63.935 ms K (4.50 times as long). The allocator
recorded the same cumulative requests. This run used the same
driver with the new release library and its generated ABI binding.

The standalone duplicate type check now fails at the declaration.
The cast in a loop range and the indexed loop invariant both check.
A small call importing both the record and the function taking it
passed all three arms. A C keyword in a record field still produced
a Clang error in the test build. The existing inline_bit field and
frozen wire layout stay unchanged.

The check consumes Cargo's artifact list from the actual JSON build
messages. Each targeted mutation gets a separate scratch directory.
A stopped run can no longer leave a fault in an implementation used by
another check. The native sweep also compiles separate copies of the
Rust adapters. Each of five probes compares the adapter with the
original Rust. A control checks the ordinary path. Selecting a fault
returns an empty result from just one entry point. The probe must
report that entry's mismatch. The integration copy receives no fault
code. The first probe build used a PathBuf where CompileError takes a
boxed path. I fixed the conversion in the driver and reran the native
sweep stage with the unchanged release libraries.

### Mutation and bypass results on 2f0700f0

Every targeted change produced a failed three-arm case. The unmodified
adapter control passed. All five early returns produced the mismatch
named by the probe. The automatic sampler used seed 1 and a limit of
40 per implementation. The targeted and sampled sets overlap.

| Module | Targeted refusals | Sampled refusals | Equivalent | Timeouts |
|---|---:|---:|---:|---:|
| excerpt | 20 | 35 | 5 | 0 |
| cap | 17 | 39 | 1 | 0 |
| diff | 25 | 40 | 0 | 0 |
| Total | 62 | 114 | 6 | 0 |

All six equivalent changes match the exact file, line and substitution
in [mutation-survivors.tsv](mutation-survivors.tsv). The private writer
preflights the entire result and leaves room for at least one caret.
The two clamp assignments write the existing value at equality. The
window's 46-column subtraction at equality gives the existing start
of zero. The last cap path iteration finds both paths exhausted.

### Final comparison on 2f0700f0

| Suite | Passed | Failed | Ignored |
|---|---:|---:|---:|
| Contract stock | 2,274 | 117 | 4 |
| Contract with two K-backed modules | 2,274 | 117 | 4 |
| exact-agent-mcp stock | 19 | 0 | 0 |
| exact-agent-mcp with the adapter | 19 | 0 | 0 |

All 117 failure names matched. Both arms passed the 5 inline tests,
8 direct fmt tests, 2 direct unsaved tests and 18 imported fmt cases.
The initial 116 stock failures recurred. The additional case was
tests/it/forma_rows_check.rs:478, with 11.759725 ms on stock and
13.65599 ms with the adapter against a 10 ms budget. There were 109
failures in it, 1 in llp1248_wave1, 1 in pages, 2 in ported and 4 in
vnext. Both Cargo commands exited 101. The [evidence](evidence.json)
includes the failed probe compilation under prior_attempts and the
successful sweep retry in rung 2. It retains both failed Cargo steps.
The failing suite and the remaining unported groups prevent rung 3.

## Group handoff and generated input checks

Each GROUPS.tsv row has a directory with a local coverage table. A table
alone reserves no work. The state in GROUPS.tsv is authoritative. The
root check enumerates the available check scripts and propagates failures.
The render check retains the original oracle under the crate root.

In addition to the exhaustive small sets the native sweep now feeds one
million seeded cases to each of cli_unified, cli_quoted, cli_excerpt and
cli_cap_diagnostics. It varies line breaks, controls, multibyte delimiters,
clipping around 140 scalars, empty and missing files, arbitrary path bytes,
dot and parent components, malformed disk input and column endpoints. The
first trial of seed a32b11e8 matched all cases, including 683,479 malformed
UTF-8 inputs. Rust str parameters have no malformed UTF-8 domain. Those
bytes are checked separately at the K boundary and as failed disk decoding.

An SDK test deliberately unsets both checkout variables. Cargo's former
test target directory sat outside the temporary checkout, so its binary
correctly failed to find a checkout in both test arms. The test target
now lives inside the scratch checkout. The tests still run unchanged.

## Paths progress

The Unix SDK machine addresses both real and mocked host completions. A
nonadvancing delimiter mutant hit 180 s. Bounding the iteration by input
length and doing the same for the lossy formatter eliminated two timeout
cases. New vectors cover exact capacities, a forged parent cursor,
terminal resumption and valid multibyte names before the end of the
display path. Both root.lsrk and workspace_policy.lsrk refused 40/40
sampled changes on the rerun. Ordered transcript replay passed 67 SDK and
133 policy tests. The initial policy replay had 47/133 passing. An eq_at
call with too few bytes in the message caused a bounds trap. I added
a remaining-length check. One million generated cases then matched for
each group of readers. No malformed UTF-8 is passed as a Rust str.

The real Directory comparison initially found an unhandled status 15 in
the adapter for an outside static-data read. The correction passed 8,404
comparisons. The first read protocol replay failed test_cli_read_charge_15
because its inactive-policy case expected the active root. Checking the
supplied root when there is no policy restored 155/155. The walk replay
passed 84/84. The synthetic host sweep agreed on a million operations
per entry, including 952,157 read errors and 417,079 truncated walks.
These results exercise the CLI policy. The dependency itself still runs
in Rust in the real host comparison.

### SDK and workspace audit follow-up

The new allocation and protocol cases cover exact input loans, directory
frame growth, replay after termination, empty subdirectories, non-UTF-8
components, and heap order on an unsorted set. A first scratch test for
an active read resumed with a zeroed active flag and failed. Initializing
the flag as in a real read corrected that fixture. The second audit kept
three read and four walk mutants. One read mutation lost the guard on
malformed UTF-8 before conversion to a length. I added a check that a
rejected request has no published relative path length. Equivalences are
in paths/mutation-survivors.tsv.

The six original exports-map cases and 136 further boundary cases matched
across the three K builds, with one additional protocol test. The native
reader matched 1,315,315 JSON inputs including 315,315 refusals. The
Value adapter matched one million parsed inputs for each operation and
caught five separate bypasses. The pull reader, radix, number and JSON
sources are the unchanged root modules of base snapshot 006.

A scratch metadata-only Rust invocation with a hand-selected search path
failed before the suite. It lacked included reference files, libc and a
consistent set of serde artifacts. Only Cargo builds with the original
lockfile are used for integration evidence.

### Stock and render with the executable inside the checkout

The original suite passed 2,276 Contract tests, failed 115 and ignored
4. The render integration passed 2,275, failed 116 and ignored 4. Both
passed 19 exact-agent-mcp cases. Both sdk_root cases passed on each
side. The additional failure was the 10 ms Forma write limit with a
best sample of 13.255608 ms. The same test had failed on both sides
in a previous run. It remains a failure. The [group evidence](render/evidence.json)
records the comparison. This run used snapshot 005 for the three render
modules before adoption of 006 for strict JSON escapes.

### Workspace patterns and package manifests

glob 0.3.4 MatchOptions::default folds ASCII case. Its new() constructor
would instead compare case-sensitively. The local K glob module implements
the workspace subset with required literal separators. One byte per path
offset records possible prefix matches. Unicode scalar classes and ranges
are parsed in K. The seeded comparison matched a million patterns and
paths. Two initial class mutations survived. Added exact ASCII range
endpoints, multiple nonrange letters and a trailing hyphen.

Manifest inspection uses the same base 006 reader for memberships,
dependency versions, export mappings and design paths. A first generated
case with root / and export ./ correctly returned no parent, but still
published the name length. K now clears it. The next million cases
matched, including 375,910 negative results. The three-arm replay passed
97 cases. Two faults in the condition traversal previously timed out.
The reader now bounds the traversal by the number of table words, which
exceeds the number of edge traversals in a finite preorder tree.

The glob sweep (seed 44a1be37) checked one million pattern and path
pairs against glob 0.3.4. The first 40 seeded mutations exposed a
missing ASCII range endpoint and a bracket starting with a literal
dash. Four more cases cover both. The manifest sweep (75ee2093)
compares workspace membership, nearest dependency keys, entry paths,
and named or inferred Forma files. An absent parent in the last
case incorrectly published a name length on refusal. The corrected
implementation matched all one million cases, including 375,910
negative responses. A second exports audit exposed the minimum
diagnostic buffer size, now tested at 127 and 128 bytes.

The f871cbfb9 integration update brings the dependency inventory to 898
non-base K files, with trig and the semantics reproduction codec removed
upstream. All 18 vendored base modules still match snapshot 006.
The root and standalone group checks compare the bytes with the published
snapshots before any build. They fail on an unpublished or outdated file.

The separate paths run before the outer resolver was installed used
base 006. K replayed 67 SDK, 133 policy, 165 read, 86 walk and 143
export tests in all three modes. The first export audit had 37
refusals, one survivor and two timeouts. Its rerun after the bounded
condition walk and extra capacity tests refused all 40. The old
integration returned 2275 passes, 116 failures and 4 ignored on both
sides. Of those failures, 115 were common. The Rust-only failure was
the newest-job assertion in forma_check.rs:470 and the adapter-only
failure was a 12.047806 ms row write in forma_rows_check.rs:478.
All 19 MCP cases passed both ways. The detailed output remains in
the paths evidence history.

Comparing the public result alone missed an extra internal request.
All eight failing scripted traces were view lookups of missing entries.
The original supplies a throwaway unreadable field there. K now produces
the same final refusal directly for a view and asks to publish an
unreadable export only for source resolution. All 276 package traces
and all 154 specifier and relative-path tests then passed.

## Agent group

The release Cargo log has two serde_json artifacts with the same version
and distinct features. Using the first for a public Value passed to
contract caused E0308. The shared group driver now chooses release target
libraries for --extern and keeps the full dependency search path.
The face sweep (5ca7a117) compared a million cases each for canonical
JSON, type text, tool signatures and SHA-256 face digests. Both loan
growth and original borrowed arguments were exercised. The initial
52 vectors gave 37 face and 16 value tests including the extra ordering
and short-buffer test. All three injected bypasses changed the result.

The initial package mutation run refused 27 of 40 changes. Four
looped until the timeout and nine survived. The timeout cases forced
phases 1, 13, 14 or 30 even on a different response. The revised
transition loop bounds one step by the number of phase labels. All
valid cycles require an intervening host request, so the bound is
independent of input size, including directory depth. Five more
declaration transcripts cover membership, invalid locations and
non-string versions. A separate loan test checks retry before mutation.
The revised package suite passed 282 cases and the million-input
resolver run still agreed, including 934337 refusals.

### Tool effect and manifest checks

The initial 22 complete manifests matched with the sends fact from
exact_plan_analysis. This boundary was removed. The compiler refused
a duplicated base_compare export when pa_scans and base/text were
joined separately. Merely importing base_validate failed the no_alloc
certificate on plan_utf8 and plan_reader_str. Keeping the unchanged
text source with the plan-analysis scans join, staged as text.lsrk in
scratch, passed the Lean gate. This arrangement shares both the symbols
and the certificate. The vendored plan/code decoder is the upstream
plan version, with the additional error fields and iterator.

The new adapter passes through four columns of the original plan.
The K scan matched a million bodies, including 129016 positive cases.
The compositional replay still passed 22/22 with the real code pool
and derive indirection. The JSON reader matched 1000000 cases, including
490066 refusals and 92697 invalid encodings. Bypasses for the manifest
entry and the five individual to_json methods produced mismatches. The
five methods were checked as free functions with the same bodies in the
probe because Rust forbids adding inherent methods to external types.

### Resolver mutation follow-up

With the finite transition loop the first recheck had six survivors
and no timeouts. Exercising each backing slice independently, including
the exact 515-byte minimum for a one-byte specifier, invalid state,
a zero-length ancestor and a full arena, left one redundant check.
The latest isolated three-mode replay passed 282 cases. The new
package audit rejected 39 out of 40 mutations, with the remaining
case documented in paths/mutation-survivors.tsv. The combined run
that began before the guard still uses the former transition loop.

The first combined agent run stopped at the projection harness with
E0432 (missing exact_plan). The standalone projection probe already
had that dependency. Selecting the release artifact in the group
driver fixes the discrepancy. A separate complete entry comparison
ran 1,000,000 generated plans at seed da7a17c9. The Rust and K results
agreed on all 250094 refusals and 749906 complete manifests. The
generator varied the actual Send body, nested shape, consequence,
route, query and face. It included 499840 Send bodies. The adapter
comparison includes the domain-separated hash of every success.

### Render and path integration during the compiler change

The root check with package resolution linked under 2f0700f0 saw
2,275 passing tests and 116 failures on stock. The adapted crate
had 2,276 passes and 115 failures. Each ignored four, and the 19
dependent tests passed twice. Only stock failed the Forma row write
budget, at 10.419873 ms. The two lists have 115 common names.
The package audit still had the four timeouts and nine survivors
from before the transition guard. The run failed both Cargo suites
and detected the update to 9d7587d8. Its logs are archived under
scratch/old-resolution. The parallel agent driver had completed
all native comparisons and parity replays, including the million
complete plans. I stopped its first audit after the compiler change.
Earlier replay counts are historical until repeated under the new pin.

## Compiler 9d7587d8 and path dependencies

The new compiler accepts the full agent join. Its 19-module release
build retained 1156 residuals of 2509 sites, up five from the previous
1151. The source now uses a single joined copy of text and the
vendored plan-analysis scans. All ten path entries and the Linux
filesystem join built with Lean. Cargo release builds explicitly
disable thin LTO for standalone rustc drivers. Both former strict zip
calls now check arity before zipping on Python 3.9.

The Directory fixture check passed 8404 comparisons and 15 bypass
probes with the K filesystem port. The trace contained 8153952 bytes.
The new directory join follows the published order and changes only
the generated-binding include path of the Linux driver. The adapter
does not link the filesystem binary.

The previous session dependency now uses missing.lsrk as a stand-in.
No coverage is assigned to cx.rs here. At seed 51983c11 it agreed on
1000000 scripted OS completions including 832045 absent results and
407228 invalid encodings. The first audit admitted an endpoint fault
when the canonical reply was empty. Empty replies are impossible for
real canonicalization. Adding that protocol case gave 331/331 and
40/40 refusals. Mixing stale root objects first produced duplicate
laser_cli_parent symbols. Rebuilding both archives with the same
header fixed the link. The real resolver run matched 4641 cases
including 3852 refusals and rejected the missing-key bypass.

The module-schema port's join verified 6077 of 9032 sites, with 2955
remaining. A private Cargo graph builds the unmodified dependency
adapter. It enables two serde_json features to materialize K answers,
so sharing its feature set with the unrelated CLI reader would have
changed the oracle. The adapter is only passed as a separate alias.
Two successful local modules, including an import, and an unlisted
module extended the live comparisons to 4644 with 3853 refusals.
The upstream adapter uses serde for Node, ModuleSchema, defaults and
other result types. This boundary stays partial under R10.

## Grant-source readers and diagnostics

The lexer carries distinct Rust and TypeScript whitespace, comment and
attribute rules. Its parenthesis stack stores control and join flags. Its
template stack tracks braces inside substitutions. K converts scalar
indices back to UTF-8 byte ranges for the host. A scan can produce no
literals or withhold the result entirely. The same distinction applies
to a missing key and one which cannot be proven absent.

The initial seeded comparison exposed a Rust character opener followed
by a final backslash. Rust rejected the unfinished escape. K initially
treated it as a lifetime. A dedicated vector and a check for the second
byte cover this. The first sampled key mutations stalled on empty
search prefixes. A loop budget of one candidate per byte boundary
keeps a failed progress mutation observable. The second sample exercises
regex line breaks, attributes with no closing quote and the colon and
assignment sides of TypeScript initializers containing a line comment.

A separate generator varies dependency and substitute JSON, import
spellings and raw grant initializer text. The initial comparison caught
a swapped JSON tag for objects and arrays. After the fix, the K readers
agreed with Rust on a million cases, including 167,571 with invalid
bytes. Declaration order and duplicate secret names come from K in the
published data seam and grants ports. The join selects reachable
declarations, with the current shared base text module imported once.
The plan-analysis device table and the lowerer's send lookup are also
upstream K. Nothing is transcribed from the Rust checkout to build K.

The host retains file and directory handles during the synchronous IO
loop. It marshals syntax trees into preorder storage, retains original
spans, supplies text and table loans and materializes CompileError.
Only a K request advances the directory walk. The application driver
compares full errors, source IDs, warning order and paths. It also
checks unknown and missing literals, ignored directories, files nested
at and past depth six, and abandoning diagnostics on an unreadable
source. Grant files remain below integration until the full suite passes.

The bounded child-process scanner searches only the bytes preceding the
first module specifier. A trailing import keyword on that prefix still
resets the search for calls. The new transcript also distinguishes
identical-length property names from actual grant keys. An empty list
is recorded as a dash and an empty element as a zero-length entry.
The private test retries both exact capacity and one word short. The
first reruns detected every seeded change in uses and kept. In warnings
they left two equivalent changes documented in the group ledger.

On compiler 9d7587d8 the complete reader and application group run
passed 1,455 three-mode cases. Six bypasses produced the expected
differences from Rust. The ten implementation samples covered 400
changes, with 390 refusals, ten documented equivalents and zero
timeouts. This includes all 538 application tests, 1,138 filesystem
comparisons and 2,246 warnings. Application and directory generators
each processed one million inputs. An unmodified CLI and dependent
suite over this adapter is still needed for integration.

## Warning order and SDK root inputs on 91ed8193

The grant host had selected the base table by name and prepended a
child-process use to the other candidates. The new schedule accepts
the locale handles and the final IO state and does both in K. The
host maps the selected ID back to borrowed keys. A malformed Strings
with no base table continues to fail only when a read is needed. The
Rust transcript now includes 24 combinations of table position, no
table argument, and three kinds of child-process use or its absence.
Each compares full diagnostics and their order. A mutation that
rejected exactly four output words escaped at first. The child-only
case now detects it. The sample refused 40 of 40 changes after adding
that case. The directory comparisons include other locales containing
a purpose key that the selected table can lack.

SDK discovery uses four invocations harvested from the Rust checkout
tests. Stable names stand in for temporary paths during the three-arm
replay. The installed binary still runs under the actual checkout and
its copy outside it in the unmodified tests. All 71 SDK comparisons
passed in the first run at this pin.

Nine optimized batches of 2,000 quoted strings on the shared Linux
host gave medians of 4.677 ms for Rust and 22.174 ms for K at this
pin, about 4.74 times as long for K. The allocation probe counted
28,000 calls requesting 9,998,000 bytes for Rust and 2,000 calls
requesting 426,000 bytes for the adapter output. K also borrowed
1,024 stack bytes. This measures cumulative requested allocation,
with no peak resident memory measurement. Run ./check.sh bench.

The first root run with 91ed8193 ran out of shared disk space while
copying files for mutant 21 of excerpt. That invalidated the sample.
The audit now records the underlying command error if the output
table was never created. The root driver requires fresh reports
whose Rust and compiler pins match the run.

## Filesystem and schema refresh at 513a16a27

The published filesystem host now supplies a target OS flag and retains
a directory stream for the new host operations. The CLI uses the
upstream join and its eight base 006 inputs in a temporary directory.
A direct comparison with that join in the original filesystem directory
gave identical output bytes. The two host files are upstream lib.rs
and host.rs with the generated include made relative.

Module schema now uses ms_materialize. K converts its published results
to typed binary rows. The upstream adapter moves fields into the Rust
types without running a serde decoder on those results. Keep the
separate crate graph to compare original and adapted schema calls in
the same process. The CLI resolver still uses a local missing-file
helper until the session group publishes its interface.

The long mutation run can span a dependency refresh. Before integration,
the driver compares both path dependency joins and the filesystem host
with the staged builds. A difference triggers a complete paths check.
This avoids linking an old K interface to a newly published host.

## Grants on 91ed8193

The complete eleven-module run matched all 1,481 cases under optimized
native, sanitizer and Pilot builds. Six injected adapter early returns
produced six named differences. The sample rejected 430 of 440 changes,
including all 40 scheduling changes. Ten equivalent changes have entries
in the ledger. None timed out. The schedule verifier certified 21 of
29 sites. The remaining eight checks run at runtime. The latest run
retains 1,138 filesystem comparisons and 2,246 warnings. Application
inputs and directory entries each have a separate million-case sweep.

## Rendering on 91ed8193

The clean rerun after the scratch failure passed all 182 three-arm
tests and all 178 Wasm vectors. Lean certified 152 of 329 sites in
the local K files and 374 of 733 sites in the Wasm join. Seed a32b11e8
produced a million comparisons with 683,479 malformed inputs. The
additional sweeps covered 65,025 document pairs, 19,600 path pairs
and every Unicode scalar. All five adapter bypasses and 62 targeted
changes produced mismatches. The separate automatic sample rejected
114 of 120 changes, with six documented equivalents and no timeout.
The targeted and automatic changes can overlap.

## Combined integration on 335a4d45

The first four-group overlay replaced the render, paths, agent and
grants bodies simultaneously. Both the unmodified and adapted CLI
passed 2,275 cases, failed 116 and ignored four. The failing name
sets were identical. Both passed 19 of 19 exact-agent-mcp cases.
The two Cargo invocations exited 101. Neither run justifies rung 3.

All 69 named checks passed, including two SDK, 13 asset path, three
agent manifest, seven account, five MIDI, six grant reader, five
renderer and 28 formatter and unsaved cases. This demonstrates that
those tests ran. Tests exercising unported parts of the command or
compiler beyond a K call still require input replay for those parts.

Of the failures, 108 were in it, four in vnext, two in ported and one
each in pages and llp1248_wave1. The design-write check recorded
10.834915 ms on stock and 12.539794 ms with K. Other failures included
ReplyRefused, unrepresented tables and missing format-7 constructs.
One run agreeing on the set of failing test names says nothing about
the equality of all failure details. No failing assertion was changed.

## Mutation records across compiler updates

The full 335a4d45 run used fresh mutation samples. The later guidance
for update 6 permits a completed sample to follow an unchanged K
implementation across compiler changes. The driver now stores the
input and output digests and the sample's actual compiler pin beside
the scratch table. A clean scratch directory still runs kmutate.
The K import graph is walked from both the mutated module and its
generated replay, including private helpers and upstream modules.
Changing a module, generated replay, imported text module, Rust vector
transcript or command invalidated reuse in five separate probes.
An incomplete or timed-out table cannot seed a cache entry.

The 335a4d45 renderer benchmark took 4.387 ms for Rust and 21.613 ms
for K, median of nine paired batches. The allocation counts remained
28,000 and 2,000 with 9,998,000 and 426,000 requested bytes respectively.
The host also lends K a 1,024-byte stack array.

## Lead group audits on 335a4d45

| Group | Three-arm cases | Bypasses detected | Mutations refused | Equivalent | Timeouts |
|---|---:|---:|---:|---:|---:|
| Render | 182 | 5 | 114 | 6 | 0 |
| Paths | 1,801 | 39 | 388 | 12 | 0 |
| Agent | 317 | 17 | 454 | 21 | 0 |
| Grants | 1,481 | 6 | 430 | 10 | 0 |
| Total | 3,781 | 67 | 1,386 | 49 | 0 |

All 36 samples used the actual compiler pin of this run. The effects
module has only 35 possible mutations. The other 35 modules each
sampled 40. Re-reading the tables through the scratch cache gave
the same outcomes and equivalence ledgers. The separate 62 targeted
renderer mutations and 178 Wasm vectors are excluded from this table.

The manifest suite ran all three original cases with their face inputs
and projection policies. The native sweep matched one million manifests
including 250,094 refusals. The K assembly advances a five-word cursor
and owns the ordered rows. On a short loan, the Rust caller still
restores a saved cursor. It also materializes the public web manifest
by selecting the records at the IDs returned by K. This boundary is
explicit in coverage. Tool faces and hashes need only typed input
marshalling and output conversion.

## Shared K providers on 335a4d45

The shared build uses direct sibling imports and borrowed arenas. The
root links all provider tests together and runs them as native tests
and exported Wasm functions. A group runs its Rust oracle separately.
A provider passing both targets earns no credit for a consumer still
using Rust storage. See SEAMS.tsv, LEAD-NOTES.md, EXPORTS.md and NEEDS.md.

The first adoption replaces the grants traversal, file table and
diagnostic publication. K owns the typed error and controls the
order and scope of reads. Four additional checks omit a real call
or replace the returned result. The 402-line grants.rs row is now
complete at rung 2. The grants group passed 1,685 replays with
optimization, sanitizers and Pilot, 204 on Wasm and all ten bypass
checks. Of 520 mutations, 507 failed and 13 are documented equivalent
changes. None timed out. Together the four lead groups ran 3,985
cases in each native mode, 71 bypass checks and 1,515 seeded changes
(1,463 rejected and 52 equivalent).

At the first joint gate with that adoption, both original and adapted
Cargo suites exited 101. Each recorded 2,275 passing contract tests,
116 failures and four ignored, plus all 19 exact-agent-mcp passes.
Two timing budgets changed sides. Stock alone failed the breaking
write at forma_rows_check.rs:478 (13.46973 ms). The adapter alone
failed growth.rs:104 (1.523775003 s to 7.278166307 s, 4.8x).
All other failure names matched. The comparison does not establish
rung 3. Lead-only evidence names the 13 pending independent checks.

At 549c1a092f the CLI tree gained more partial consumers. The local
inventory now includes 61 boundaries and 22 provider needs. The 43
current partial rows span 24,630 assigned lines. The updated 1,493
unchanged K files in vendor include the base 007 subset. The directory
adapter uses the filesystem owner's new pump loop, with only the
generated bindings include path adjusted. The refreshed paths check
passed without resampling any unchanged path implementation.

### Mutation reuse after the provider refresh

The agent build appends vendored plan scans to its text module.
Changing row_deps updated that join even for JSON writers unrelated
to scans. A values sample had started before this was detected. The
older five-probe rule above would also resample every other agent
module. The lead direction now limits sampling to edited implementations
and changed tests or vectors. The driver separately hashes the sampled
implementation, test root, transcripts, command and kmutate binary.
An imported provider update still forces ordinary verification, replay
and integration. The evidence preserves the old sample's pin and full
input hash and separately reports the new full hash on such a hit.
Legacy entries can only acquire this key by matching their complete
historical input and output hashes. For the prior agent join this used
the pre-refresh vendored scans reconstructed from 31c92dfab7.

### Grant scanner storage on 549c1a092f

The new seam_grants_link validates one specification without allocating
a GrantSet or using its rows argument. The initial refreshed check
replayed 34 of 35 kept cases. Its zero-row test expected a capacity
failure. The scanner now uses the caller's u32 loan for the actual
seven-word scan state, initialized in K on every call. The upstream
validator receives a zero-length rows loan. The adapter now lends
seven stack words instead of allocating 1,024 + 16 * source length
words. Replays poison the state before reuse and cover both zero and
six words. All 35 passed on -O3, sanitizers and Pilot. The first run
stopped before the Cargo comparison. I stopped its agent driver after
it saved the values sample, to avoid unrelated resampling after the
provider refresh. The next run uses verified prior agent samples.

### Snapshot 007 and the combined adapter

On compiler 335a4d45 the stock and adapted runs of the unmodified
contract and exact-agent-mcp suites now agree on all failed test names.
Each contract run passed 2,275, failed 116 and ignored four. Each
dependent run passed all 19. All 69 explicitly tracked cases ran and
passed in both runs. Both Cargo commands returned 101. This supersedes
the earlier timing-sensitive difference and leaves rung 3 blocked.

The four-group run recorded in lead-evidence.json also exposed a new
survivor at kept.lsrk line 39. The new data seam no longer runs out
of scan storage at the old limit. A malformed grant with no diagnostic
space still has to fail as a short loan. The new vector drives that
failure. I reproduced the old survivor by replacing the sentinel test
with false in a scratch copy. The unmodified K passed and the modified
copy failed test_cli_kept_capacity. The original run is retained here
so that the failed audit and its reason can be inspected.

The follow-up grants/check.sh --group passed on 335a4d45 and base
007. The kept sample now rejects all 40 mutations. The other twelve
samples were reused. The group passed 1,685 three-arm tests and 204
publication Wasm tests. Of 520 mutations, 507 failed as expected and
13 are explained in grants/mutation-survivors.tsv. None timed out.
The combined Cargo comparison above predated this test-only change.

### Resolver callback on 3214567e

The adapter now links shared/missing_key.lsrk with the session group's
cli_cx_key_step. The earlier independent K implementation remains a
comparison input for session. The paths group passed 1,801 cases and
detected 41 of 41 bypasses including a skipped key call and a replaced
answer. A surviving mutation exposed an unchecked directory request
after canonicalization failed. The replay now rejects that request.
All 40 sampled edits to the shared key driver were refused. Across ten
files the group rejected 388 of 400 with 12 recorded equivalents and
no timeouts. The source row remains partial while schema conversion
retains Rust storage. The first run crossed the compiler pin change,
so the group ran again on 3214567e with the unchanged mutation samples.

### Shared clients on 3214567e

The missing-path branch in resolve.rs now takes the complete ordered
key bytes and end offsets. Unix path equality and policy membership
are decided by paths/overlay_lookup.lsrk and the shared overlay,
context and resolver stores. The adapter lends the input map keys
and consumes K's reply. The group run at 953aed81e0 passed 1,803
native cases, two wasm32 probes, all 43 bypass controls and one
million generated resolutions (seed 187ef92a, 934,337 refusals and
334,256 IO requests). It rejected all 40 overlay mutations, with
428 rejected and 12 explained over the 440 samples in the group.

The kernel style tree consumer is generated with the owner's
shared/vendor.py tree selector. It supplies both the actual operation
layout and the transaction used by the joined test. The CLI builder
checks child ranges, stages the batch and hands the written prefix to
the kernel. The bake group owns integration with resource lifetimes
and patch application. No coverage row is promoted by that example.

### Policy publication on 3214567e

The new policy check passed 1,806 cases and 45 bypasses, including a
skipped initial workspace call and a replaced per-file limit. Of 440
mutation samples 430 were rejected and ten are in the paths ledger.
The first read run left eight differences unobserved. The new cases
probe an empty file component, an empty listing root, a terminal cursor,
invalid path bytes, mismatched limit errors, an error marker at byte
zero, an oversize relative prefix and a root already ending in slash.
All 40 read mutations now fail. Construction publishes both limits on
a successful open. K handles accounting before UTF-8 conversion. This
still leaves host directory storage and the choice of captured versus
on-disk diagnostic input in the adapter.

### Agent manifest publication on 3214567e

The checkpoint is now part of the K tool transaction. It validates
all 15 fields before advancing the cursor and requires a well-formed
committed range. Rust supplies loans and copies the K result. The
first mutation sample exposed missing coverage of a malformed success
from the producer. With new cases that check the unchanged cursor,
the commit sample rejected all 37 changes. K also constructs every
field of the public web tuple. Its replay compares 21 complete Rust
tuples. Checking a selected tool ID alone would miss field swaps.

The group passed 377 native tests, 39 wasm32 commits, 21 wasm32
projections and 22 controls. Seed da7a17c9 exercised a million plans
including 250,094 refusals and 499,840 sends. Of 552 sampled changes,
529 were rejected and 23 were equivalent. None timed out. Changing
the web source cursor at end of input could only affect the loop
after all IDs had been selected. An independent change to the ID
cursor instead failed 14 of 21 cases. The other new survivor follows
a latched short-buffer failure through an unsuccessful tuple close.
Both are recorded in agent/mutation-survivors.tsv. The combined
unmodified suites remain a separate gate.

### Provider selection at 03cc742837

The lower owner supplies checked compilation, rows and parameters as
separate K modules. Its generator stopped at the second declaration
of CL_TAGS_BAD. The design row provider selects the same constant
as the tags group. The consumer removes one identical line before
the owner's reachability pass. No other declaration is changed.
Run `python3 -B oracle/lower_snapshot.py --check` with the lane
environment to compare all ten sibling files and run the owner's
suite. On 3214567e all 66 tests passed in three native arms and
on wasm32. These include 662 Rust comparisons, grouped in 46 tests.
The generated operations retain the source generator's whitespace.

### Workspace policy adoption

The directory driver lends backing memory and executes requested calls.
The filesystem owner's K now transfers descriptors, tracks live tickets
and lends each name batch until K releases that level. The CLI K driver
selects the diagnostic input even when a present capture is empty. The
group replay passed 1,812 tests on each target and rejected all 49
bypass and replacement controls. Of 440 mutations, 429 were refused
and 11 have explanations in paths/mutation-survivors.tsv. None timed
out. This closes workspace_policy.rs at rung 2.

### Shared clients after handoff

The 149 frozen declarations are reachable through a relative link
under shared. This avoids two copies of a record layout. The 58 shared
modules now expose 459 public records and functions when the frozen
records are included. The 67 tracked operations cover 42 distinct CLI
rows and eight external rows. The two host-facing checks use source
and symbol leases, or a terminal plan and an ordered error batch.
The terminal fixture compares 317 bytes on success and two locations
on refusal. Empty diagnostic suffixes and zero-sized byte and code
pools exposed differences in the first mutation sample. Tests now
exercise those exact bounds.

The latest shared join passed 124 checks per target. The samples
rejected 2,253 of 2,275 changes with 22 documented survivors and no
timeouts. All six remaining requests passed their final samples,
including the repeated-child tree index, the empty line table and the
manifest client's undeclared and absent-name paths. Each operation
was committed after its own successful join.

### Resolver and test data

The two built-in bodies were originally lent to the Rust adapter by
the pinned include_str constants. They now occupy 22,269 source bytes
in K. The test generator reads the original files independently.
The adapter retains static loans after the K copy succeeds. A first
mutation sample left four boundary changes alive. Explicit probes
for short prefixes, watcher path resumption and package ends rejected
all four on rerun.

The first asset build across modules could not confirm the no_alloc
certificate on plan_is_portable_asset_path. Linking text twice led
to duplicate ABI exports. The final replay uses one base text unit
and keeps the predicate in it for the duration of both runs. The 29
asset inputs supplied 75 filesystem reads and one source-only loan.
Their 32 ordered watch paths and 17 parser diagnostics exercise
production K from the CLI, lower and plan owners. The underlying
syntax and SVG parsers remain reference producers in this replay.

### Paths verification on 3214567e

K now returns the exact two built-in package sources under paths/builtins.lsrk.
The adapter keeps a static loan. The workspace overlay consumes the schema
owner's input and declaration loans. It no longer reconstructs a CLI module
in Rust to decide how to resolve it. The 872-line resolve.rs now joins
root.rs and workspace_policy.rs at rung 2. Both test files remain Rust
oracles. The last run passed 1,848 replays on each target, 55 bypass
checks and 445 of 456 mutation checks. The ledger explains the other
11 and no mutation timed out.

The lead check exited 1. Stock and adapted Cargo both exited 101.
Both CLI runs had 2,275 passing, 116 failing and four ignored, with
identical failing names. The 69 tracked cases and all 19 agent MCP
tests passed in both. The failed_steps field retains both failed
runs in lead-evidence.json. This result gives no rung 3 credit.

### CLI source case replay

The lead handoff at 98a52e120c follows the last unstaffed entry in the
group list. Every group already had a directory for its coverage ledger.
The lead therefore checks for any file besides coverage.csv before
taking a new group. The 17 earlier group directories with work in
them were excluded from this search. The shared type handoff remains
complete and all open groups are ready.

The corpus observer invokes the pinned tests in child processes. It
preserves the failing Shop formatter assertion and separately probes
each app graph, keeping failed files unconverted. The replay compares
lexer rows with the syntax owner's native and wasm APIs. Its typed
plan and EXCL comparisons use the plan owner's codec and projection.
The app_text filter and two static-file error cases in boundary.in
are test-local stand-ins. They cover the file events and replies in
these cases only. The compiler, runtime, renderer and evaluator still
provide reference events. No production coverage is inferred from
these tests. The only C in the wasm replay supplies memmove, which
clang generated for overlapping copies in the plan/account owner.

Initially the generated wasm suite defined cli_verify_plan twice.
The separate three-way tests require a helper each. The combined
unit now has one definition and imports only the second unit's tests.
The first lexer control used the shortest input and missed a changed
newline token. The control now uses an input containing a newline.
The first combined run and the failing control remain in lane scratch.

### Dependency refresh at aa4e82d684

The two published document modules differ in their traversal functions.
The first byte mismatch was at line 543. Both copies retain the owners'
exact bytes. The lower snapshot stages its own copy from consumer and
the syntax services use the syntax snapshot. The lowerer's generator
now emits sites_ops as well. Its previous duplicate CL_TAGS_BAD
definition is fixed upstream. Removed the local deduplication.
The lower interface check passed all 690 Rust comparisons, 71 native
three-way tests and 71 wasm tests. The collection reader projection
changed as well, so it was regenerated from the plan owner's selection
and checked against it. The style tree selection is unchanged.

### Control and motion test inputs

The motion observer sees 250 original calls and 21 further calls
behind stock assertions. The control observer sees 645 original
calls and another 35 behind assertions. Each probe retains the
original expression or literal. The observation table pins each
case separately, including original failures. The CLI result tests
use the corpus publication helper. K also checks the actual slot
denials and parses the supplied design sources. The Forma consumer
comes from the owner's oracle/vendor.py. Its generated types match
the CLI's vendored Forma types byte for byte. The observers still
use Rust for compilation, migration, formatting and execution.

### List replay and asset compatibility

The lexer, application and terminal plan readers, and CLI reply
owners cover 514 list calls. A pair of tests have no source at all.
The observer records lexical operations, branch identity, return
types and reference indices. K replays the operation order against
the type owner's frame directory. The vocabulary group supplies the
implementation and test generator for the original subprocess call.
Its join runs only under the group scratch path. The first list
result unit imported base_accept without needing JSON. Removing
this unused import resolves LSR0202.

The new bundle visitor accepts a syntax lease. The CLI uses the
classification and observation entry points, so the join now stops
at cl_assets_static_path and resumes at cl_assets_visit's comment.
All 1,848 comparisons per target and 55 bypass probes passed.

### Route and pagination inputs

The page observer runs the original Rust PlanBuilder edits. It
preserves the input bytes and precise BadReference answer before
each assertion. The comparison uses table 59 and fields 2 and 5
from the plan owner's schema. The CLI normalizes only the kernel
schema digest for the plain-plan SHA-256 comparison, matching
pages.rs. The pinned Rust path fails the historical fixture digest.
The observer keeps its exit and compares K with the live answer.

### Observer link size

The independent observation executable used to be linked once per
Rust file. Two links failed when the shared build filesystem filled.
The common case_runner.py stages one private module per file, links
one executable per group with debug symbols stripped and dispatches
by original module path and test name. Each case still runs in a
separate process. The routing replay reproduced the original ordered
case table and digests byte for byte with this observer.

### Media reader inputs

The three shared modules from kernel/schema are vendored verbatim.
The media oracle uses ScSpan, the whitespace and delimiter helpers
and both icon parsing functions with the base text owner. The
file reader comparison projects the test-local decisions into K.
The expected Rust observations stay in scratch. The reader join
keeps every call, sorting frames only for repeatable comparison.

The first reader check hit BoundsTrap on a one-character closing
line in input 1202. Matching a prefix with eq_at requires enough
remaining bytes. Explicit width tests fixed it. Both ABI drivers
then matched all 4,951 inputs. A changed JavaScript source marker
caused the reader comparison to reject input 2265.

## Layout and text measurement

A single observer executable now dispatches each file through its
own generated module. The text width tests already have a helper
called cases, so the dispatcher gets a separate name. This keeps
the original helper and its parameters intact. Each test still runs
in a fresh process. Four extra probes exercise 50 calls beyond stock
failures. The codec also reads the baked output when present, which
keeps changes to either side of the bake visible.

## Style and theme

The theme test expects a particular debug panic. Unwinding alone
cannot identify that result. The observer retains the original
assertion and checks its string payload. The earlier failure in
that body matches the unmodified suite. Additional probes run the
remaining variants independently. The formatter check compares the
output bytes of consecutive calls on the first result. The vocabulary
tests reuse the group's own K source join and the lowerer's warning
rank function. A second copy of cl_same in the join caused a
duplicate declaration, so the existing joined definition supplies it.

## Warning and stack depth

The two largest inputs contain 9,045,074 and 72,189,074 bytes.
Embedding both as escaped strings in every comparator costs more
than storing the runs of indentation. The observer retains full bytes
for the two ABI drivers. Only the larger three-way tests use a second
representation. A byte arena owns the reconstructed source. The raw
scanner borrows it and a fixed scratch array of 262,144 u32 values.
The streaming path asserts continuity through the last token. The
ordinary generator remains the default for all other groups.

The plan codec needs five scratch words per derive plus storage
for slots, resources, pages and arguments. The alias and 3,000-derive
fixtures exceeded 4,096 words. All three passed with a larger loan.
The group now reserves 32,768 words. The resulting 136,672-byte
Wasm frame exceeds the default stack. Optional stack sizing in
the replay helper joins the records and plan source, dropping the
records import and making plan functions private to the test.
Only the zero-argument test functions need export. All 461 comparisons
passed with 1 MiB. This keeps the producer's original contents in
vendor/plan. The Wasm linker rejects custom arguments with arena
loans between modules. Native continues to use the normal imports.

The depth scanner now lends the scratch slice to a helper around
the entire raw-token loop. The generator marks any source containing
a backtick for the larger template stack. All 27 cases passed in
122 seconds on the first complete run with this change.

## Diagnostic and spelling inputs

The subprocess observer records the actual command arguments, process
status and both output streams. Absolute paths can appear twice in
one response, first in their ordinary form and again inside JSON.
Canonical and noncanonical temporary paths both need normalization.
Successive runs agreed on the call and command digests after that
change. The K checks cover usage, help, JSON and human report channels.
They retain observed messages and validate the shape of the response.
They do not reconstruct every diagnostic's prose.

The first Wasm spelling build failed the two no_alloc certificates
on the imported style name functions. The vocabulary group's approach
also works here. Joining the base text module in the same source
makes the calls visible to Lean. The style and syntax providers
retain their original algorithms and both certificates.

## Sizing lexical replays

One diagnostic fixture needs a 648,037-word lexer stack. Using it
for every small source made the three-way pass take 250.6 seconds.
Sizing the buffers by powers of two kept the same input order and
verified all 1,073 frames in 58.1 seconds in a separate run. This
timing includes compilation, machine load varied and the second
run had a higher fuel ceiling. Every frame still compares all raw
and logical records, errors and decoded bytes. The ABI drivers
continue to receive the original unsplit stream.

### vNext observations

The original formatter assertion stops before the last app inputs.
The media and chrome tests also stop at the pin. The observer retains
those exits and adds separate inputs, recorded as probe rows. It
compares byte offsets for the two explicit insertions. For changes
captured as whole files only the before and after text is observable.
An equivalent contiguous replacement exercises the syntax edit
provider without claiming to reproduce how the CLI selected a fix.

### Runtime helpers

The tests use the shared support runner and kernel indirectly.
Capturing only source strings missed the inputs to those helpers.
Temporary observers now log the plan and viewport at boot, each
action or URL, ID lookup, node request and event. K checks the
framing, plan data, test payloads and selection table digests.
Rust executes the engine and supplies the observations.

### Component outcomes

The final comparison alone misses an accepted plan or a refusal
on either side of a compiled and inline pair. The observer records
both sides before the test compares them. Three larger outcomes
exhausted the default 4,096 words of temporary storage. Replaying
the same three with 32,768 words succeeded. The component group
uses the larger allocation for every plan and retains the original
plan bytes in the observer digest.

### Preflight input paths

Temporary package names occur in file contents as well as paths.
The normalizer replaces the PID and variable part of the name in
both absolute paths and relative sibling references, keeping the
app sequence number. This preserves the difference between two
packages in the same fixture. The input digest covers the normalized
paths and contents, process arguments and local binding responses.

### Command ownership

The verify oracle records command arguments and the job directory in
a local child. Executing the downstream compiler here would duplicate
the semantics lane's work and obscure exactly which arguments the
CLI selected. SDK names are raw Unix bytes for filesystem and job
requests. The missing-SDK message uses UTF-8 replacement characters.

The TypeScript observer captures the exact serde request and
publication order. A temporary process returns success, refusal and
malformed payloads. Runtime source filtering uses the plan provider's
own predicates and the source indices of module and fetch rows. The
host retains canonicalization and process I/O. There is no native
TypeScript tool pack in this environment. The gated test still reports
its skip, and a separate probe captures the writes that follow it.

Command rendering uses byte ranges into a retained result, an output
loan and pairs of stream and end offset. Source graphs go through the
base JSON writer. Driver type errors and lists of widget names use the
layout producer's quoted-string routine. The scheme projection copies
the lower producer's byte append and warning line functions, dropping
the unused decimal import. These projections use committed K sources.
No runtime table is taken from Rust.

The raw driver response requires a typed check even after the generic
JSON reader has accepted it. The comparison covers missing and extra
payloads, malformed results, duplicate variants, nested location values,
integer and floating diagnostics, invalid hex and unsupported bytecode.
The trace suite checks completion ordering, including wait before
reporting a write error, and stale session tokens. The browser-free
preview harness captures stdout and stderr separately around the pinned
loop. It checks the exit value independently of the human layout.

## Command group verification

The command check passed at 0ed751a7b4. The 16 implementation modules
passed 3,133 comparisons each on native and Wasm. Native runs compare
optimized code, sanitizer builds and Pilot. The audit refused 625 of
640 mutations. The remaining 15 have equivalence arguments in the
group ledger. No mutation timed out. The Lean builds recorded 18,577
approved and 9,559 residual checks across the module builds.

The observer invoked ten original cases and one additional probe.
Both targets matched 17 calls. The Wasm scanner matched 962 raw
tokens. One original TypeScript publication case returned early
because its native tool pack was absent. The probe replayed the five
fixture writes independently. This gives no evidence of a live
tool-pack run. The command adapter is still pending.

## Forma server partial verification

The first seven modules passed 1,480 comparisons on each target.
The native runs check optimized, sanitizer and Pilot results. The
audits refused 278 of 280 changes, with two documented equivalences
and no timeouts. Lean counted 5,456 approved and 2,692 residual sites
across the builds. The observer checked 729 observations in 79 cases,
including 293 wire requests. The checks cover framing, dispatch,
journal parsing, recovery, commit, argument parsing and selected
design decisions. The method bodies do not yet have end-to-end K
replays. Both sources are partial and all seven test rows stay
untouched.

The next verification at 93e102dbbf passed 2,159 comparisons per
target across 12 modules, including startup, history, snapshots,
retention and transaction decisions. The mutation audit refused
477 out of 480 changes. Three were equivalent and none timed out.
Lean counted 7,624 approved and 3,482 residual sites. This remains
partial file coverage.

### Forma CLI and server

At 73b61bddb1 the observer ran all 79 pinned integration cases and
captured 729 observations. Checks passed 3,828 comparisons per target
including 292 streams carried from the line reader through the
method boundary, response, event and flush, and six raw packet cases.
The intentional crash has no answer. The 760 mutation samples had
749 refusals, eleven documented equivalents and no timeout. The
release and Wasm builds recorded 14,079 approved and 6,637 residual
sites. The response fields from other groups are provider loans.
The server has no live stdio adapter in the combined crate yet.

The journal uses the CLI path group's JSON reader and the Forma
view temporary name parser unchanged. Cursor, quoting, SHA-256,
UTF-8, numeric formatting and ordered JSON use base snapshot 007.
The local code supplies parent ordering, duplicate-aware stale names,
the bounded queue of issued inverses, file publication, recovery,
wire framing and output policy. Changing a reply loop in the
joined test to two explicit writes resolved a Lean cutpoint failure.
