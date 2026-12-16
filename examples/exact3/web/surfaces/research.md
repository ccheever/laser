# SDUI publication in Laser K

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Compiler, Interop
**Author:** Codex
**Date:** 2026-12-15

[observed] This lane extends the experiment in LLP 0042 under the scope
fence of the web plan. The branch keeps all changes here. Astra 6.3,
Fable and Neon have open seats because the lane brief prohibits
independent reviewers. These are author observations.

## Deferred templates

The two ASCII scans in Rust became one byte walk with a remembered
closing tag. A later script takes priority. Using the base text validator
before scanning excludes malformed input even when an earlier byte
would produce a domain error. The caller lends result capacity, K owns
all writes and the return length. The first direct test compiled the
verbatim Rust function in isolation. It compared all 177 vectors on
three builds plus a capacity and malformed input test. It did not
exercise the crate boundary. Timing uses the safe island template.

## Module emission

All eight source modules are immutable K data. The browser tests need
both the original and emitted forms. The first 329 three-arm tests
compare both forms against Rust and include whitespace, quotes, regex,
UTF-8 and byte boundaries. No runtime reads of the Rust checkout supply
these assets. The transfer costs one caller-sized copy for the raw asset.

## Streaming head and publisher

[observed] The reference uses two ordered maps. K consumes sorted input
and selects distinct URLs in ascending order, with the last matching
specifier winning. This costs quadratic comparisons and no temporary
index allocation. The writer builds the four fields in one loan and
only commits their ends after admission. The frame loop failed the
Lean gate in its original context and passed as a helper. Imported
WebSpan and the two head records avoid a declaration join. The private
JS constants still require a body join. Snapshot 006 supplies UTF-8,
case comparison, scalar encoding, decimal formatting, SHA, base64 and
JSON quoting. No private implementation of those libraries is needed.

## File publication

[observed] A sorted four-word index and one append-only byte store
replace the map of owned vectors. The caller lends storage. K allocates
spans within the draft and retains old paths and digests through the
last propagation round. Only the successful row count commits the new
table. The caller releases the entire draft after consuming its active
spans. Rust still resolves plan literals and fetch parts before handing
them to K. The Rust adapter copies the final active bytes into Rust-owned
vectors for consumers outside the port. It performs no rewriting.

[observed] A local borrowed path stopped a write to the store. Passing
the view directly to lookup and equality ended both loans before rehash.
Lean accepted the hash and document loops after the inner operations
moved to helpers. The output-only rule of LLP 0037 applies to every
borrowed buffer, including the table. Rejected drafts contain scratch.

## Cost and limits

[observed] See [the raw samples](baseline.txt) and the measurement plan
in [README](README.md). Each sample covers 20,000 calls. Rust runs the
pinned function bodies compiled with rustc -O. K uses the release static
archive through generated bindings. Both paths allocate fresh output,
consume it and compare checksums. K also validates UTF-8 on entry. Rust
receives a str. The memory figures are retained output capacities in
bytes, excluding temporaries and allocator overhead.

| Workload | Median K elapsed change | Paired range | Median absolute Rust control change | Rust / K capacities |
|---|---:|---:|---:|---:|
| Safe island | +266.33% | −26.13% to +613.20% | 35.51% | 160 / 92 |
| Unicode module | +95.97% | −6.72% to +433.91% | 2.61% | 61 / 62 |
| CSSOM write | −70.80% | −76.76% to −0.12% | 14.96% | 534 / 585 |

[observed] Combined process peak RSS was 3,096,576 bytes on this Mac.
The adapter's publication scratch starts with four times the input length
for the heap and five individual workspaces of at least 32 KiB each,
plus indexes. Its peak includes the retained old and new files. No
isolated peak or integrated timings are available for the full build.

[inferred] Run-length copies of unquoted text could reduce loop overhead
in the two slower writers. Compare with the same scan in optimized Rust
and profile draft copying in the integrated system before drawing a
performance conclusion. The CSSOM result compares a single scan with
two Rust replacements. Its result does not establish language parity.
Keep shipping Rust. Reassess the K compression gap separately. Reproducing
the reference requires the encoder decisions of brotlic at quality 11 and
window 22 on arbitrary emitted input. Existing K base snapshot 006 has no
such provider. Fixed asset sizes would hide regressions.

## Language assessment

[inferred] Keep the checked copy and lexical borrow rules for this port.
The following two independent draft trials could reduce boilerplate.
Neither is required for correctness. No compiler change is part of this lane.

### Sub-RFC A. Export immutable bytes

[inferred] For a literal of type Slice[u8], trial a named read-only
export with a length and a borrowed view scoped to the loaded artifact.
A caller cannot mutate it, retain it across unload or use it as mutable
storage. Test zero-length, NUL, Unicode and the eight JS modules in the
Pilot, native and Wasm paths. Reject any mutable alias, stale lifetime
or byte discrepancy. Compare build-time copying with the current asset
writer. A generated copy helper is a smaller alternative. These constants
are read at build time, so there is no expected runtime emitter gain.

### Sub-RFC B. End a read loan at last use

[inferred] Trial ending a nonescaping immutable local slice at its final
use on all paths before a new edit of the backing buffer. Limit the trial
to direct byte windows. Keep a loan live through any possible later use,
including descendant views and back edges. The region lookup before
rehash is the positive case. A lookup after rehash, a retained subslice
and an alias supplied twice to an edit are negative cases. Compare
generated checks and instructions with the two explicit temporary
windows. Reject the trial on any accepted stale read or weaker check.
Until then use the temporary windows and prefer precise loan diagnostics.

## Evidence boundary

[observed] The linked Rust library supplied the template, module and
head vectors. The private publisher bodies were compiled verbatim
against its public chunk and sanitize interfaces. The plan predicate
oracle uses stand-ins for plan accessors, with real plans exercised in
the adapted tests. The published table checks every name, body and order,
including changed references across a six-file chain, invalid binary
content and the absence of a head. No compression comparison is claimed.
The unmodified P2 tests cover other groups, including auth code read
straight from disk. They ran in the adapted workspace but the entire
file cannot count as differential K replay.

[observed] The ABI probe separately bypasses each of the eight adapter
operations and checks that its comparison changes. A combined nine-edit
mutation triggered 160 failing checks in the replay. The separate
kmutate sample uses five faults per production file. It is not exhaustive.
See [evidence](evidence.json) for counts and the actual toolchain.

[observed] The first individual campaign missed two partial writes.
A class insertion could claim success without its closing quote and
the URL attribute writer could overrun instead of refusing. These
were seeded changes. Exhausting the output at each byte of the two
attributes rejected both on the second run. [The final sample](mutations.json)
refused 44 of 45. The remaining guard is redundant for the current
fixed module set as detailed in [the ledger](mutation-survivors.tsv).

## Initial integrated results at the pin

[observed] The staged run used the same differential, integration and
control functions as the default check. I checked all 149 Rust files
under web/tests, three inline test sections and eight K-supplied module
files against the pin. They matched byte for byte. All 396 replay cases
passed on optimized native, forced-check ASan/UBSan, Pilot and Wasm.
These include 387 Rust vectors plus nine K checks. Six generated input
families agreed on a million cases each. The group Lean build approved
1,143 sites and kept 1,027 runtime checks. The lead join with chunks
and sanitize approved 1,658 and kept 1,328.

| Adapted package | Suites | Passed | Failed | Ignored |
|---|---:|---:|---:|---:|
| exact-static-web | 88 | 1,040 | 44 | 250 |
| exact-sdui-server | 12 | 40 | 0 | 0 |
| exact-web-bake | 5 | 7 | 0 | 0 |

[observed] Cargo reported all ten SDUI and nine P2 cases as passing.
The strict streaming test returns early without playwright-core, so
the result gives no Chromium evidence. Three filtered child summaries
printed by failing browser tests are excluded from the table. The
unmodified control ran the 44 failing cases in a separate build tree.
43 failed at the same assertion locations. After removing the runner's
backtrace hint and normalizing the two scratch roots and temporary
directory names, 41 had identical panic messages. The two different
messages include browser subprocess output. Both builds lacked
playwright-core and the original Git index needed by omitted.rs.
The remaining failures include byte ceilings, fixture differences,
language refusals and style tests. No snapshots or budgets were changed.
See evidence.json for commands, failing names and diagnostic excerpts.

[observed] The adapter failed every_mechanism_and_pair_publishes at
web/tests/mechanism_matrix.rs line 208 twice. Each run qualified 2,700
of 2,701 cases, including seven expected refusals. First the navigation
listener and then the modal command failed with design-mode. Both
reported BadColor for TextColor. That fixture uses matrix.mode from
app.forma. Rust resolves style values before the SDUI plan query at
web/src/lib.rs line 876. This ordering alone cannot exclude an effect
from an earlier iteration. The original filtered control passed.
The second unmodified run also passed with 2,694 publications plus
seven expected refusals. See [the isolated runs](matrix-reruns.txt).
The difference remains unresolved. Keep the integrated gate failed.

[observed] The repository check timed out twice while checking LLP
references. Its final lines were `LLP references and metadata: spawnSync
python3 ETIMEDOUT` and `Gate exceeded its 60-second budget.` The
standalone reference check passed with 310 docs, 2,091 references
and zero errors. Caps passed all seven categories, all 22 caps tests
passed, and the issue format check passed.

## Compiler and mutation audit

[observed] The lane environment selects update 5, pin 91ed8193, with
its new Lean checker and Rust 1.100.1. Neither silent-findings nor the
stale-base list flags this directory. All nine vendor files still match
snapshot 006. A scan of all coverage.csv files found one row for each
of the five inputs. The compiler checked the joined graph with zero
diagnostics. No duplicate declarations, signed 64-bit slices, floating
arithmetic or arenas occur in this implementation. The largest production
local buffer is 4 KiB. The large publication replay uses an explicit 2 MiB
Wasm stack and executes the exports in Node.

[observed] Five variable needles remain. Compiler update 2 fixed these.
The equal-length comparison checks both lengths. The CSSOM tests now
include one differing last byte for each needle. The digest loop reads a
previously filled 44-byte slot and the rule lookup reads a previously
filled span of the same size. Additional private tests distinguish two
equal-length declarations and two distinct script hashes, retry a
duplicate when full, and require a refusal for a style hash when full.
The byte comparisons remain guarded at every call.

[observed] The [repeat benchmark](baseline-steer.txt) used the same
workloads, 20,000 calls per sample and seven pairs. The benchmark
ran under a separate scratch directory alongside other lane work.
Its combined peak RSS was 3,080,192 bytes. Retained capacities were
unchanged. Both slower writers remained slower in all seven pairs.

| Workload | Median K elapsed change | Paired range | Median absolute Rust control change |
|---|---:|---:|---:|
| Safe island | +132.16% | +84.75% to +361.89% | 25.09% |
| Unicode module | +76.17% | +46.44% to +120.05% | 14.24% |
| CSSOM write | −68.70% | −73.86% to −60.31% | 9.32% |

[observed] The blockers are provider dependencies. The output interface
names web_brotli_bytes but supplies no encoder at this revision. Counting
compressed bytes requires the exact quality 11 encoder on arbitrary
input. A host request would move this algorithm outside K. The three
affected functions cover 13, 3 and 3 source lines respectively. Full
P2 replay needs the rest of the K build and runtime assets. The two
[dependency probes](repro/) intentionally produce LSR0102 on the absent
names. They are outside the production join. No compiler workaround
addresses either missing implementation.


[observed] The first expanded generator build failed with Rust E0433
because the adapter expected an external crate and the generator
included the bindings in a local module. Qualifying the module in the
generated harness resolved the error. The full rerun passed one million
inputs per entry for each of the original six comparisons plus SHA-256
in standard base64 and streaming head construction. Structured heads
include repeated URLs, C0 controls, HTML delimiters, Unicode, presence
versus absence of CSS, origin refusals and port boundaries. Byte inputs
include invalid UTF-8. Hashing accepts them. Text inputs must refuse them.

[observed] A separate million document inputs ran through publication
in 1,000 batches. Each batch contains one thousand document paths and
two region scripts. The comparison covers every resulting key and byte,
including the policy manifest and rewritten links. This is one million
documents and one thousand calls per implementation. No independent
claim of one million publication transactions is made.


### Publication mutation results

[observed] Each file in the complete publisher row ran with the default
kmutate budget of 40. Its copied graph was joined and tested against
the committed Rust vectors and private checks using forced native checks
and Lean. The [initial audit](audit-initial.json) lists the original outcomes and the
targeted repeats. Run `./check.sh audit` for a fresh campaign with the
expanded tests. The earlier [nine-file sample](mutations.json) overlaps
these faults and is counted separately.

| K file | Initially refused | Refused on targeted repeat | Equivalent |
|---|---:|---:|---:|
| publish | 39 | 0 | 1 |
| files | 38 | 1 | 1 |
| hoist | 38 | 2 | 0 |
| regions | 29 | 6 | 5 |
| attach | 33 | 5 | 2 |
| Total | 177 | 14 | 9 |

[observed] The additional tests caught an update acknowledging a failed
write, punctuation admitted as digits, a missing class separator,
a short key table, a growing replacement, a short rename buffer,
failed propagation and rejection of convergence on the fourth round.
They also caught treating a missing manifest comma as success, accepting
a partial digest row, writing a digest span before byte admission, and
losing the first malformed-input error. Every targeted repeat passed
on a clean copy and failed with the single change. The two identical
comparison entries on attach line 87 were tried separately, once at
each occurrence. The [ledger](mutation-survivors.tsv) explains why the
nine remaining changes preserve the results on the current domain.

[observed] Integration merge 0be676a1f changed the chunks policy
implementation and the lead's join during the full test run. The
changed origin sort is in connect mode 1. Surfaces requests document
mode 2. I reran the differential checks and lead join with the updated
providers. Keep the integration results tied to the earlier archive.

### Final replay with the merged providers

[observed] The update 5 full run at commit 43e441f9e began before the provider
merge and used 399 cases. The [post-merge run](merged-evidence.json)
includes all new boundary tests. Both used compiler pin 91ed8193,
the pinned Lean checker and Rust 1.100.1. In the latter run all 408
cases passed on each of the three native and interpreter arms and
in Node on Wasm. Of these, 387 replay the Rust vectors and 21 check
private state, refusal or capacity. The combined nine edits caused
161 failures. The group approved 1,163 of 2,205 sites and the lead
join approved 1,710 of 3,056. The remaining sites keep their runtime
checks. All eight adapter skips were caught again. All generated
comparisons and batched publications matched again.

[observed] The repository check again exceeded the 60-second reference
budget. Each standalone check passed. Caps inspected seven categories,
the caps suite passed 22 of 22, issue format passed and ref-check
reported 310 LLP documents, 2,120 references in 49,067 files, zero
errors and zero unchecked references.

## Compiler update 6

[observed] The environment moved to 335a4d45 while the unmodified
control was running. The update 5 full rerun at 43e441f9e reported
1,041 passes, 43 failures and 250 ignores for web. All 43 failures
matched the unmodified control by assertion location and 41 by normalized
panic text. The earlier matrix failure did not recur. Both dependents
again passed all 47 tests. The post-merge differential and targeted
mutation repeats above belong to update 5.

[observed] I merged the new compiler at 3fad1b859. The new shared
record and arena support does not supply the missing encoder or
publication functions. The existing graph already uses imported records
and K-owned draft storage. The private module constants still need the
group's source join. No implementation change was needed for these forms.

[observed] The [update 6 benchmark](baseline-update6.txt) repeated
the three optimized comparisons. Combined peak RSS was 3,014,656 bytes.
Noise remains substantial. Integrated cost and adoption remain open.

| Workload | Median K elapsed change | Paired range | Median absolute Rust control change |
|---|---:|---:|---:|
| Safe island | +131.36% | +129.58% to +873.66% | 0.23% |
| Unicode module | +68.47% | −66.21% to +162.97% | 28.44% |
| CSSOM write | −67.84% | −91.23% to −20.41% | 31.08% |

[observed] A fresh [default campaign](audit.json) under update 6 ran
all 200 publisher mutations with the full expanded test set. It refused
191 and left exactly the nine entries previously identified as equivalent,
with zero timeouts. Every unchanged copy passed. By file the 40 changes
yielded 38 refusals in attach, 39 in files, 40 in hoist, 39 in publish
and 35 in regions. This repeat confirms the individual retests.

### Final full check on 335a4d45

[observed] The [full check](evidence.json) passed all 408 cases on
optimized native, ASan/UBSan, Pilot and Wasm. It refused eight adapter
bypasses and recorded 161 failures for the combined nine edits. The
eight million generated comparisons and one million documents across
1,000 batches matched. Lean approved 1,163 sites and retained 1,042
runtime checks for the group. The lead join approved 1,710 and retained
1,346. The eight assets, three inline test sections and 149 Rust test
files matched the pin.

[observed] The full web run again reported 1,041 passes, 43 failures and
250 ignores across 88 suites. Cargo exited 101. The check wrote evidence
and exited 1 at the assertion requiring all suites to pass. All 43
failed in unmodified Rust at the same locations. The 41 matching panic
messages exclude two browser subprocess logs, seeded_active_browser_steps
and seeded_text_geometry. The mechanism matrix passed again. All nine
P2 cases and ten SDUI cases reported success with the same Chromium
coverage gap. Both dependent suites passed with 40 and seven cases,
respectively. The test gate therefore still prevents rung 3.

[observed] The repository check reported `LLP references and metadata:
spawnSync python3 ETIMEDOUT` and `Gate exceeded its 60-second budget.`
All four parts passed independently, including seven budget categories,
22 caps tests, issue format and the reference check with 328 documents,
2,169 references, 49,098 files and no errors or unchecked references.

## Independent audit and compiler update 7

[observed] On 3214567e the fixed replay grew from 408 to 425 tests.
The native release build approved 1,174 sites and kept 1,043 runtime
checks. The lead join approved 1,748 and kept 1,371. The 173,536-byte
Wasm library exported 20 functions. The 565,076-byte test module passed
425 in Node. All three Laser test arms passed those same cases.
The nine combined edits caused 164 failures. Each of the eight runtime
adapter entries matched Rust and each early return was detected.

[observed] The four new mutation checks and the 1 GiB failure and repair
are detailed in [the audit response](AUDIT-RESPONSE.md). The length of
each borrowed ABI slice limits representable drafts. The last doubling
saturates independently for each buffer. A separate timed run of
`probe_adapter large` reported 5,390,254,080 bytes maximum RSS on
macOS for both implementations in one process. This includes the
reference map, input and scratch. The adapter-only reproduction used
4,297,998,336 bytes after the fix. The old reproduction trapped and
cannot serve as a successful memory baseline.

[observed] [Seven paired samples](baseline-update7.txt) per workload
on the shared host used the pinned Rust bodies compiled with rustc -O
and the Lean release K archive. The benchmark process reached 3,096,576
bytes RSS. Rust and K result capacities in bytes were respectively
160 and 92 for the template, 61 and 62 for the module and 534 and 585 for CSSOM.

| Workload | Median K elapsed change | Paired range | Median absolute Rust control change |
|---|---:|---:|---:|
| Safe island | +510.32% | −90.11% to +1,764.31% | 56.79% |
| Unicode module | −33.46% | −61.04% to +218.05% | 23.96% |
| CSSOM write | −73.74% | −89.20% to +22.57% | 50.63% |

[inferred] All three ranges cross zero. Scheduling variation dominates
several samples. None establishes parity. An integrated profile would
also have to attribute the cost of packing and rebuilding the file map,
append-only region revisions and the linear search per unique style
declaration. Keep shipping Rust. The compiler's new borrowing forms
do not implement a quality 11 encoder or complete the site builder.

### P2 account script

[observed] The active group now exports web_active_account_script.
The [standalone case](p2-auth.json) builds that public function with
the seven providers in active/oracle/joint.py using the lead join.
Lean approved 10,990 sites and retained 5,388 checks across those
providers. The fixture initially contains no web sources. The exact
P2 account test and its helper compiled verbatim. Without the script,
the test failed at the auth.js read with exit 101. With pages and
gating both off, the K emitter supplied 13,155 bytes identical to the
pinned file. The test then passed. This adds a checked input for the
partial P2 row. The main Cargo run still reads auth.js from Rust's
source tree. The source checks on demo-client.mjs and tx_wake.rs,
site builds and embed builds remain outside this replay.

### Integrated run on 3214567e

[observed] The current [evidence](evidence.json) records the failed web
gate, 1,041 passes, 43 failures and 250 ignored in 88 suites. Cargo
returned 101. The control reproduced 43 of 43 names and locations.
Only the browser output for seeded_active_browser_steps and
seeded_text_geometry differed after normalization. Playwright was absent.
The ten SDUI cases and nine P2 cases reported success. The adapter
preserved 149 test files, three inline test sections and eight module
assets byte for byte. The dependent server passed 40 and bake passed
seven. The default command correctly returned 1 after saving its report.

## Ownership pass on 3214567e

[observed] Before editing, the complete default command repeated the
425-case replay, the eight million comparisons, one million publication
documents, 1,041 web passes, 43 web failures and 250 ignored. All 43
failed at the same stock sites. The dependents passed 40 and seven. The
old gate exited 1 whenever Cargo reported a failure. The new rule compares
the exact failure names with a second run of those tests on stock Rust.
It also checks exit codes, reported totals and differing panic sites.
A change of name, missing result or new failing test without a matching
control fails the gate. The control is selective. It cannot say whether
some other stock failure disappeared. This is a stock-relative rung 3,
and the complete raw suite is still red.

[observed] K owns the mutable draft, paths, import ordering, integrity,
CSP bytes, hash state, template refusal order and the choice and content
of compression requests. The foreign-library exception in the latest
steer leaves only the Brotli invocation and its I/O on the host. K picks
the emitted module, quality and window for all three size queries. The
adapter uses brotlic and copies the reader to a sink. No Rust string
emitter, digest, sort, cache or serialization of the manifest is involved.
There are no floating operands or profile-dependent Rust overflow decisions
in these entry points. The input plan is a projection of resolved facts.
The two private predicates still use the plan owner's lookup surface.

[observed] The seven-provider active join now supplies auth.js for the
whole suite as well as the negative standalone case. The Rust test fails
without the script and passes on the identical 13,155 K bytes. The other
P2 builds still need a settled site or embed tree and direct checks of
demo-client.mjs and tx_wake.rs. Starting a WebPublication job cannot
return those inputs. The provisional request in repro/p2.lsrk fails with
LSR0102. The earlier Brotli provider request has been withdrawn.

### Ownership checks

[observed] The probe discovers public adapter entries, excludes the
buffer growth helper, and checks that each has a reference expression.
All 13 entries first agree with stock Rust. A successful K result is
then changed at the generated binding, without an error status. In
separate builds each entry either skips K or runs it and discards the
answer. The harness requires the specific entry's unexpected-result
diagnostic for both controls. Panics and compile failures do not count.
For constants the probe reads the same K assets and limits the adapter
uses before Cargo compiles the scratch tree.

### Wide inputs

[observed] Two 4 GiB inputs exposed real TryFromIntError(PosOverflow)
panics after the first 583-case run. Stock attach retained the opaque
blob and stock head returned InvalidFrameOrigin. K now decides which
bodies the writer may read, overwrite or leave alone. Its binary search
takes sorted document paths, and recognizes region scripts and reserved
asset paths. Only a successful draft can move the old untouched values
into the result. The manifest path, if itself a document, must first
contribute its policy. Frame, header and semantic predicates consume a
bounded prefix whose shortest possible truncated length still exceeds
every admissible value. The batch tests include both header and tag
boundaries, 255-byte authorities, longer ones and multibyte suffixes.
Both large probes then matched, with a combined 8,593,833,984 bytes RSS
for the opaque-file and origin trial including the Rust reference.

[observed] The windowed module writer records two absolute u64 trim
endpoints and a line completion bit. The adapter lends scalar-aligned
UTF-8 windows. K carries quote, escape and whitespace state, accepts
lookahead across the seam and suppresses whole comment lines. The
digest uses the private SHA-256 operations sliced from the records
group's unchanged linked base helper. The nine complete base modules
are still checked against the newest snapshot by content. CSSOM needs
a discovery pass over all bytes before the write pass to preserve
idempotence. A deferred closing-template refusal must yield to a script
marker in any later window.

[observed] The 40-fault module sample exposed a real test gap. Replacing
the conditional newline advance by an unconditional increment at line 82
survived ordinary replay and generation. The adapter uses windows at the
last u32 length, so this case needs a direct ABI call. The new
`python3 -B repro/large_input.py single` supplies exactly 4,294,967,295
spaces with no newline and no result capacity. The unchanged K and
pinned Rust return an empty module. Rebuilding with just that mutation
and running the same vector produced OverflowTrap and exit 1. Keep the
original survivor count. This expensive test is a separate command.

### Sub-RFC C. Paged input and output descriptors

[proposal] Keep WebSpan and WebFile unchanged. Add a separate descriptor
with a store handle, u64 offset and length. Let a consumer request an
exclusive draft page or a shared read window, with the same lifetime
rules as today's slices. Advancing to the next page must end that loan.
The owner alone commits a complete sequence of pages. Exercise overlapping
renames, import ordering, a final partial page, failure after partial
emission and rollback. Compare page lookup, RSS, bytes copied and time
against an equivalent Rust representation and shipping BTreeMap. Smaller
windows may lower peak allocation while increasing traversal cost.

[inferred] The shared WebFile arena helps an in-process owner. Its current
host boundary still serializes to one u32 slice. A long mutable document,
a large sum of ordinary fields or an expanded draft can exceed it. A
streaming head also needs a common representation across escaping,
hashing and policy. The packed repro isolates this arithmetic limit on
all three test arms. Both rows remain partial beyond the working domain.

### Measurement and remaining work

[observed] The [paired baseline](baseline-ownership.txt) times 20,000
calls per sample, alternating order across seven samples, consuming all
output and including fresh allocation. The Rust bodies come from the pin
and are compiled with rustc -O. The K archive is a Lean release build.
The benchmark predates the payload selection change, which none of
these three isolated paths calls. Process peak RSS was 3,129,344 bytes.

| Workload | Median K time change | Paired range | Median absolute Rust control change | Output capacity, Rust / K |
|---|---:|---:|---:|---:|
| Template | +151.59% | +131.01% to +842.58% | 0.49% | 160 / 92 |
| Module | +104.68% | −21.70% to +629.19% | 0.56% | 61 / 62 |
| CSSOM | −67.80% | −80.38% to +111.50% | 20.68% | 534 / 585 |

[observed] The final standalone large input run took 323.42 s and
4,299,833,344 bytes combined peak RSS. It includes the maximum single
slice, 4,294,967,305 bytes of UTF-8 input, two implementations and the
foreign compressor. The longer input yielded the module `例+3\n`, size
10 compressed and digest `2e1mKBeVx7abBnkB3iF9qh2y8s/JWxUBhMLLH3DayMc=`.
This run checks correctness and memory, not relative speed.

[inferred] The template regression is consistent in this sample. Both
other ranges cross zero. None provides adoption evidence. Use an
integrated profile to separate crossing the ABI, repeated UTF-8 checks,
the two-pass CSSOM search and draft growth. Compare a caller-lent
result in each implementation with both fresh-allocation paths. Include
the complete web pipeline with the same settlement and compression
providers, and measure shipping Rust separately. Keep Rust in production.
The brief's restrictions on agents and reviewers keep the panel open.

### Verification record

[observed] The final 585 cases passed on native-o3, native-asan-ubsan,
Pilot and Wasm. The production Wasm was 181,136 bytes with 31 exports.
Lean approved 1,328 sites and retained 1,084 checks. In the lead join
of chunks, sanitize and surfaces those counts were 2,068 and 1,516.
The separate active join approved 11,362 with 5,626 residual. The
negative account script control continued to fail without its input.
The ten simultaneous faults failed 317 tests. The generator compared
13 entries one million times each, plus one million documents in 1,000
publication batches. The batches contain generated region scripts,
stale outputs and unrelated blobs. Both sets of 13 bypasses were refused.
The 1 GiB comparison, forced retry and batched fact probes passed.

[observed] The [first sweep](audit-ownership.json) is pinned to the input
graph at a70573c722. It refused 19/19 in brotli, 39/40 in module and
40/40 in parts. Suppressing newline advancement entirely caused a loop
and was stopped by the 15-second replay guard. No outer timeout occurred.
The maximum-length probe above distinguishes the other change at line 82.
Check the earlier record at its own revision. The subsequent payload work
changes the aggregate input hash. Previous pins on unchanged sources are
historical results in [audit-update7.json](audit-update7.json).

[observed] The first scratch payload control stopped before mutation.
Generated replay.lsrk sat in a directory named output inside the temporary
web tree and the lead join reported 117 conflicting declarations. Moving
build products outside that tree and linking the actual output group
restored the control. No conflicting declarations were suppressed.

## Closing run on 3214567e

[observed] Neither the compiler pin nor origin/port/exact3 had changed
since the ownership pass. `./check.sh replay` passed 585 cases on
native-o3, native-asan-ubsan and Pilot. The default `./check.sh` exited
0 and wrote the copied [evidence.json](evidence.json). It reproduced the
four vector files, replayed 585 cases on all three arms and Wasm, and failed
317 tests under the ten seeded edits. The generator compared 13 entries
a million times each plus one million publication documents in 1,000
batches. It refused 13 of 13 skips and 13 of 13 discarded answers. The
1 GiB publication passed. Lean approved 1,328 sites with 1,084 residual
checks alone and 2,068 with 1,516 in the lead join. The P2 auth case
passed on the identical 13,155 K bytes. It exited 101 without them.

[observed] The integrated web suite reported 1,037 passed, 47 failed and
250 ignored in 88 suites. The dependent server passed 40 and bake passed
seven. All 47 failures recurred on stock Rust at the same panic sites. Forty-five
normalized messages matched. seeded_active_browser_steps and
seeded_text_geometry differ in message only, as before. Four library tests
are new relative to the previous 43. Their panics on both sides read
`missing bin/esbuild under ~/.cache/exact/ts-tools/esbuild-0.28.2-tsc-7.0.2`.
That directory is absent on the shared machine. No surfaces entry is involved,
and installation is outside the lane's fences.

[observed] [audit-payload.json](audit-payload.json) sweeps payload.lsrk.
kmutate found 92 possible faults and tried 40. The unchanged copy
passed the full differential in 1,146 s. The command refused 37. Three equivalent programs survived. Two change the guard
on the module file name at line 29, whose constant names always produce
8 to 18 bytes in a 32-byte buffer. The third relaxes line 40 to
`diff<=0` after line 39 has already returned on zero. The ledger gives
each argument. `./check.sh verify-audit audit-payload.json` passes on
the committed inputs. audit-ownership.json stays pinned to a70573c722.

[inferred] No assigned file changed state in this run. publish.rs remains
complete at rung 2. The module, stream and webview rows remain partial
because each still calls the foreign Brotli encoder, and the stream head
and attach draft share the u32 single-store limit. The P2 row remains
partial until a settled site and embed build exists in K. The stock-relative
rung 3 gate passes. The raw Cargo suite is still red on stock-equivalent
failures, so the crate does not reach an unconditional rung 3.

## Steer pass: moving what Rust still held (3214567e)

[observed] The steer of 2026-12-15 asks each lane to move into K what
Rust still holds and to raise a row only when the check shows K owns the
work. Compiler 3214567e (update 7) was already the pin of the closing run,
so its counts stood: 585 replayed, 47 web failures equal to stock, both
dependents green. Of the seven review items, per-entry R9 controls, R13
content comparison, the u32 growth cap, the stock-relative gate and the
recorded sweep inputs were already in place. No float or overflow-setting
logic is in this group's scope.

[observed] What Rust held, per row:

| Rust file | Held in Rust before | Now |
|---|---|---|
| sdui.rs | brotlic encoder call | Same. Named foreign library. Raised to complete |
| webview.rs | brotlic encoder call | Same. Raised to complete |
| stream.rs | brotlic call; any head whose fields or output passed one packed u32 slice (adapter panic) | head.lsrk takes fields of any length. Only brotlic remains |
| publish.rs | attach drafts over 4 GiB (adapter panic or capacity error) | Unchanged. Returned to partial: the draft and the lead's shared file map are u32 |
| llp1184_web_p2.rs | site and embed builds, source reads | Unchanged. Blocked on a settled K build |

### The windowed head

[observed] head.lsrk adds web_surfaces_head_start, _step, _finished and
_part. The caller keeps every field and lends, per call, windows of the
two fields K names in state words 1 to 4. The windows are at least 512
bytes unless they end the field. K keeps the phase, item and rank counters, the
compare offset, a buffered SHA-256 (eight words in state, the partial
block in a 256-byte hold) and the script escaper's dash run in caller
loans. It validates frame origins first, through the chunks policy builder
on one origin at a time, and checks that specifiers strictly increase. It
streams CSS through sanitize's style part escaper and import map JSON
through base_quote and sanitize's script part escaper, hashing as it goes.
It selects integrity URLs by windowed byte comparison with the later
specifier winning ties, as serde_json's map does. Last it splices origins
into the chunks policy at its `; frame-src 'none'` marker. Every output
byte is written by K. The adapter switches to this path when the packed
fields would pass u32::MAX - 1024 or the output buffer would have to pass
u32::MAX, where it used to panic.

[observed] Checks: every one of the 14 head vectors replays through the
parts path in K with 512-byte windows. Three K tests compare the parts
path with the single call on long fields. Pattern, quote and multibyte
boundaries straddle window edges, URLs share 600-byte prefixes, and one
URL is a proper prefix of another. A tie selects the later specifier. Unsorted and repeated specifiers are
refused. A misuse test covers each loan size, each state slot and the
finished state. The generator compares head_windows with Rust on all one million
generated heads and on a long variant of each. The long variants have
500-byte shared URL prefixes, specifiers up to 700 bytes, digests up to
600 and CSS around the 512-byte edge. The ownership probe gained head_windows as a fourteenth entry. 14/14 skips and
14/14 Rust answers were refused. The fault shim poisons
web_surfaces_head_step's output.

[observed] The whole check at fcb1e4fc69 passed: 602 replayed on three
arms and Wasm (196,377-byte module, 35 exports), 319 failures under the
ten seeded edits, Lean 1,532 approved and 1,275 residual alone, 2,273 and
1,707 in the lead join. The web suite again had 1,037 passed, 47 failed
and 250 ignored, all 47 at stock's panic sites, and the dependents passed
40 and 7.

[observed] repro/head_large.py compares a head with a 2^32 + 1 byte style
by output lengths and digests. It was not run. Free memory was about
5.9 GB with swap nearly full, and the comparison needs about 16 GB. The
parts path is exercised at small sizes on all arms. Its u64 offsets are
unbounded by u32 in the code, but no run has crossed 2^32 through it.

### Sweep records per file

[observed] Sweeps previously hashed the whole test graph, so any edit
voided every record. Each new record also carries a hash per swept file:
the pins, that file, check.sh, vendor, linked and the lead's shared
inputs. The default check verifies all of them. audit-payload.json was
restamped while its whole-graph hash still verified. audit-ownership.json
was restamped after `git diff a70573c722` showed no change to brotli,
module, parts or their inputs. The join order and the oracle are not
hashed. Tests only grow and every check replays them all.

[observed] assets.lsrk: 40/40 refused. The first attempt never seeded a
fault. Its unchanged copy failed after 637 s while a scratch differential built
a different Rust tree into the same Cargo target directory. The rerun used
one tree.
