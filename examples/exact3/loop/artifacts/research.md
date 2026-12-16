# Artifacts in the parallel Exact3 study

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Compiler, Verification
**Author:** Codex
**Date:** 2026-12-15

## Libtest counts

[observed] The paired log scan in oracle/baseline.json runs the shipping
functions extracted unchanged from evidence.rs with rustc -O and calls
the Lean release archive through generated Rust bindings. Each of twelve
trials rotates Rust, K and a second Rust control. Both consume 11,136
shared bytes 500 times and return 8,000,000. No per-call heap allocation
appears in either counter. The median K/Rust ratio was 10.87, range
7.59–14.03. Median absolute Rust control drift was 0.55%. These extrema
describe samples on a loaded host, not confidence limits.

[inferred] The full UTF-8 validation walk at the K boundary is a likely
cost. Rust receives validated str. Measure validation separately before
attempting an integrated optimization. Keep fixed-width checked decimal
parsing and explicit checked or wrapping addition. Calling K for each log
also costs an ABI crossing. No integrated performance claim.

[observed] The imported UTF-8 and whitespace functions come unchanged
from base. The parser uses short byte windows and a private record to
distinguish a valid zero count from a malformed line. No new syntax is
needed for this section. The lane brief excludes reviewers and remote
commands. Astra 6.3, Fable and Neon seats remain open.

## Workspace identities

[observed] Native and Wasm Lean builds accept the stack of normalized
components and the length-prefixed SHA-256 frame. The path caller lends
one byte per input byte. Directory hashing uses a local arena for 25
framing bytes plus the path, a 32-byte hash and a 64-byte output. Every
push can fail. The digest comes unchanged from snapshot 007. The host
still performs discovery. No parity claim for this operation.

## Commands and evidence

[observed] An explicit frame stack replaces recursive shlex splitting.
The lexer retains its source separately from token output. The step
table holds three words per step plus one per argument and assignment.
Each layer can increase temporary byte storage. The Rust projection
keeps target declaration strings and K resolves conflicting target
kinds at lookup. K retains one current match bit per filter until
the final summary of a run. Quiet runs can split at a count line.
Bun's last terminal summary is independent of earlier printed counts.
The original eleven evidence tests passed through the adapter after
refreshing the bindings. An earlier adapter build had failed with
E0425 for lo_artifacts_chain because it used the preceding archive.
The original unindexed stock run is in oracle/unindexed.log.

[inferred] Repeated metadata scans trade CPU for a simpler projection.
An indexed target table and a measured comparison with the complete
dispatch path are still needed before adoption. A local iterative
parser suffices without a change to K.

## Cargo commands and cache identity

[observed] The shell lexer is shared with evidence. Cargo disables
separator expansion, canonicalizes the manifest word after closing
its shared byte view and inserts environment pairs in sorted order.
The word table has nine header words plus one span per argument and
two per distinct variable. The key uses snapshot 007 JSON quoting.
The three test arms and the production Wasm ABI matched 454 vectors.
The pinned Rust parser remains the oracle. The first direct graph
build reported 983 approved and 741 residual checks per target.
A wide end-to-end ownership claim would be premature while Rust
still acquires targets and snapshots and drives child execution.

[inferred] A shorter borrow ending at last use would save one saved
manifest slot. The deferred append avoids any alias and needs only
one index. Keep the existing lifetime rule until measurements justify
a language change. The sorted insertion loop can cost quadratic time
in assignment count. No integrated speed claim.

## Workspace discovery and effects

[observed] The caller can lend a Git listing and two literal paths to
the resolver. K rejects escapes, requests canonical paths, emits Cargo
locate-project, decodes a root with base_pull and base_unquote and checks
the resulting tracked path a second time. A failed initial stat is saved
until Cargo has a chance to give a more specific diagnostic. Duplicate
root keys and escaped field names are covered. The 20-word state costs
160 bytes and a completion 48 bytes. The Rust effect driver currently
loans four times the input length plus 4 KiB, with a u32 ceiling. K
allocates one extra byte per byte of the locate reply for unquoting.
The driver refuses oversized replies. Invalid JSON uses a generic
diagnostic. Rust still joins candidates, projects optional fields,
formats OS errors and runs Git. These limitations preclude full credit.

[observed] A borrowed list of target rows trades allocation for repeated
linear scans. On the initial vector corpus removing the manifest lookup
did not change the answer. The follow-up regression uses an unconventional
binary source path, both the workspace manifest and a member manifest,
and an unrelated path. Rust and the adapter agree on all three. A
separate boundary reproduces shlex's fallback for an embedded NUL.

[inferred] A shared immutable workspace table would remove repeated
copies of tracked bytes, especially for many distinct manifests.
The lead can call the published key, option and normalization functions
now. The table and full error projection still require a joint contract.

## Guard and execution

[observed] The wrapper program is a byte artifact in the shipping
implementation. The K code emits it with shell quoting and separate
private, shared, simulated and debug paths. The comparison compiles the
original Rust formatting expressions in both assertion modes. All four
outputs agree byte for byte, including apostrophes in paths. Running
the wrapper still needs sh and the invoked host utilities. K does not
interpret the shell. The guard is partial while Rust owns environment,
file modes, path setup and the temporary directory. The adapter begins
with 16 KiB per wrapper and doubles on capacity refusal.

[observed] K requests a drain after shell failure or cancellation and
stores the first error. In the first version, during a simultaneous launch and cleanup error,
the original Guard::shell propagates the cleanup error via the question
mark operator. The initial mapping therefore needed to distinguish the retained cause
from the returned error. The update below fixes that case. One 40-byte row
holds accumulated success, timeout, code and two charges. A timed-out
run ends the fold. Control flags select wrapping or checked arithmetic.
The adapter retains the process result, application of the deadline and
the one-shot Drop latch. It does not yet replace the process driver.

## Cargo selection, private targets and ownership

[observed] The 29 additional cases use the pinned argument and selector
expressions inside a private child of artifacts. K emits length-framed
arguments including the doc separator, handles the clippy format and
turns run into build. A package pattern consumes UTF-8 scalars, permits
star backtracking and still compares an exact package ID. Exclusion wins
over a name match. The match uses fixed cursor storage. A retry of a
long suffix after a star may revisit many characters. Rust resolves the
metadata arrays, package environments, dynamic library search paths,
snapshot handles and doctest eligibility. No integrated parity result.

[observed] For private targets K expands the early pool when requested
and inserts each name and unit into a sorted set in a caller loan.
Each unique target and each distinct member pair take 16 bytes.
Insertion is quadratic for reverse-sorted input. The adapter still
builds the tier layouts. A real dispatch measurement should include
construction, repeated pool rows and reconstruction of the Rust map.

## Build integration and mutation findings

[observed] The stock lead check stops at duplicate ledger entries. An
isolated graph using its source assembly initially failed with a duplicate
base_Decimal. Routing BaseJsonStep to the joined base and reusing the
process JSON exports fixed this. The scratch graph linked four groups
and checked all 503 fields of 89 records on the three test arms and
Wasm. The approved and residual totals were 4,905 and 4,395 per target.
The lead files are unchanged. The earlier group build had 1,245 approved and
908 residual sites per target.

[observed] During a scan-loop rewrite an edit removed two cursor updates.
The native contract stalled in lo_artifacts_count. A process sample
located the loop and the interrupted run was discarded. Restoring the
updates passed the Wasm comparison and all 21 binding controls. The
helper was also caught appending a literal backslash-n to a disposable
Rust test. Replacing it with a newline restored the independent stock
and adapted regression. The early sweep ran while sources were being
edited and had invalid controls. Only the frozen source sweep counts.

[observed] The pre-merge bounded sweep sampled eight sites from each of fourteen
files. Its quick stage reported 95 rejections and 17 survivors. The
15-second Node watchdog is inside the comparison command, so a timeout
also appears as a nonzero exit. Three rows taking 18 seconds (count 71,
workspaces 13, evidence 10) remove loop progress or termination. Count
them separately from value checks. The follow-up command tests every
occurrence of an ambiguous token on a surviving line. Two no-op early
returns are explained in mutation-survivors.tsv. No exhaustive claim.

## Timing update

[observed] The second paired sample in oracle/finalbench.json has median
K/Rust 9.35, range 6.83 to 10.29. Median absolute drift between the
two Rust controls was 5.78%. The log allocation stays at 11,136 bytes
and neither implementation allocates in the counted loop. The earlier
measurement is preserved for comparison. Only this named scan has
paired timings. Neither integrated latency nor peak live memory has
been established. No subsystem is ready for adoption.

[inferred] First measure eliminating repeated UTF-8 validation using
a validated input boundary. Then measure a fused summary and newline
scan against the same optimized Rust iterator with equivalent checks.
Keep the host control, input length, overflow setting and release mode
paired. No change to the K language is proposed from these data.

[observed] The expanded comparison refused 15 of the 17 survivors.
Since kmutate reports the line and token without a column, the follow-up
tested 20 substitutions in all, including both or tokens on the final
stat check and the five or tokens in the result-shape check. The added
checks cover member selection, NUL quoting, a full separator buffer,
canonicalization, a non-file stat, audit CR handling, malformed rows,
checked overflow, reply capacity, and the boundary of a pooled job.
The original 112 samples remain in the f4bc35ab0e commit. The recorded signature
covers the compiler version, joined code, vendor tree and fast-stage
inputs. The follow-up reruns from source with its own comparison script.


## Adoption of the shared output and digest modules

[observed] The merge of 9103dc16d5 published both contracts. The
release build now has 1,332 approved and 1,098 residual sites per
target. The native adapter retains six u64 words for row zero and
six more per run. Documentation leaves both accumulated times alone.
The shared fold checks both additions before touching the total. A
separate path preserves wrapping when the Rust settings permit it.
The public error now follows Rust cleanup precedence on double failure,
while the first launch cause remains in private state. Cancellation
waits for the drain completion.

[observed] The new directory implementation lends two spans, nine
prefix bytes and the path to the shared digest. For a path of n bytes
it builds n+9 text bytes and n+25 scratch bytes, excluding arena spare
capacity. The first implementation needed only the latter frame.
The new table removes the local length and hexadecimal loops, at
the cost of another copy. A segmented digest interface could avoid
that copy. No language change is needed. The size-guard test isolates
the pre-allocation block after UTF-8 validation and supplies path
lengths near the u32 limit. It checks the actual condition without
requiring an allocation of four GiB.


## Shared revision verification

[observed] The latest graph assembled all seven landed groups using
the lead's imports. The scratch build verified 7,226 sites and left
6,822 residual per target. The 89-record, 503-field probe passed on
the three test arms and Wasm. This proves that the modules link and
the records cross. The common check stops at the inventory overlap
before launching group checks.

[observed] A new sweep with the updated compiler inputs and the previous
regressions built into the fast command tried 112 faults. The fast
command exited nonzero on 108. Three removed the only step past a
delimiter and are separately classified as nonprogress. The eight
other slow nonzero results were repeated with a longer limit. All
eight produced assertions. Of the four survivors, two were equivalent
short-buffer returns and the other two failed added tests. One test
keeps a final lone CR in successful doc output. The other executes
the actual size condition in isolation, as described above. The
bounded total is 107 observed check failures including that scalar
probe, three nonprogress faults and two equivalent changes.

[observed] A targeted-fault run on the shared computer exceeded its
15-second Node limit. A fresh full core run passed all 12 targeted
comparisons with actual assertion failures and all 21 contract bypasses.
The first adapter binary was stopped after 34 original cases to switch
to the shared implementation. Its results are separate from the
subsequent indexed run. The current overlay retains four Rust warnings
about now-unused imports, variables and selector helpers.

[observed] The paired release rerun in oracle/sharedbench.json measured
a median K/Rust ratio of 9.34 with range 8.25 to 9.71. Median absolute
drift between Rust controls was 2.34%. The 11,136-byte shared input
and allocation behavior are unchanged. The original Rust remains the
shipping implementation.

## Indexed control

[observed] The indexed control finished 48 of 51 successfully. The
environment fixture asserted Cargo profile ancestry. Two android-tool-apk
variants exceeded the existing 30-second limit in the 75-case admission
test. The ignored whole-table audit reported four unlisted paths across
three files and missing build-directory ownership. The stock command
below passed on a separate retry with no fixture changes. The original
failure remains in the group result. See oracle/stock-admission-retry.log.

    cargo test --offline --locked -p exact-loop --lib -- --exact hourly::regressions_tests::cargo_admission::cargo_output_selectors_used_by_hourly_rows_are_admitted --include-ignored --test-threads=1

The adapted admission case also passed on its full run. A timeout
followed by a pass does not establish any relative performance claim.

## Cargo products under compiler 3214567e

The parser gives each well-formed token one arena row with a shared
LoSpan into a decoded byte loan and the index just after its subtree.
This permits a direct jump over unrelated objects, including nested
arrays. Lookup retains the last key, matching serde_json::Value.
The depth stack holds 128 indices. The shared JSON reader rejects a
128th nested container itself. Diagnostics retain its byte cursor.

K decides the default member set, doctests, executable selection,
library and integration headers, version components and crate names.
Binary rows are sorted by name with last publication winning. K
uses those rows twice, for the environment and for EXACT_TEST_TOOLS.
A host retry discards unpublished bytes and repeats no process or
file operation. The host still calls std::env::join_paths, tempfile,
copy and Command, holds snapshot owners and applies the emitted values.

Cost remains open. The two pure phases parse metadata separately to
preserve the order of docs and toolchain effects. Arena nodes have
four u32 fields. Two decoded loans use one byte per source byte.
The final output grows up to the ABI limit and the adapter still
copies strings at publication. Package lookup is linear per selected
run and sorted binary insertion can be quadratic. No whole-plan
timing or adoption claim follows from a line scanner benchmark.

## Hourly test children

Both the worker-count and toolchain tests start a child via the
test support command, which clears ART_REACHED. The extra child
replay uses the same test executable and original child cases, sets
the observation destination, and retains the lane's Cargo job cap.
It checks good outcomes and both invalid worker values, 0 and wrong.
The child cases exercise K command inputs. Dispatch still consumes
the worker setting, topology, readings and calibrated budget. A
named call alone cannot establish the processor comparison.

## Ownership checks on compiler 3214567e

The adapter still owns operating-system objects. The port moves typed
decisions from those objects into synchronous K functions. The Rust
test files stay byte-identical in both indexed trees. The separate
oracle copies private functions from the pin and supplies deterministic
host replies to compare pure phases. No production ABI parameter
is floating-point. Coverage follows the tested parts of each row.

### Evidence

A length-framed package stream replaces the Rust target lookup layout.
K decodes declarations into an arena containing LoTarget, constructs
the five selector spans, judges the log and publishes the changed
LoOutput only after the message fits. Return 4 requests growth. The
output row and the previous failure survive refusal. Borrowing a
Slice[u64] from an Arena[u64] failed in the small target_view example,
so the projection uses a caller-provided scratch slice. Loading a
very large declaration stream and materializing steps still require
a segmented ABI. The adapter quotes length limits in BLOCKERS.md.

### Audit

The separate oracle extracts three original isolated cases and calls
the unmodified fixed helper on the same input as K. An additional
scan compares every UTF-8 candidate selected by the stock inventory,
plus the profile, excess-hit and exception-growth fixtures. A marker
detects a failed comparison even inside the original catch_unwind.
K decides line exclusions and retains hit order. The private Rust
regex supplies match spans and fixture captures. A combining mark
accepted by the stock regex defeats a simple alphanumeric predicate.
The selection case uses the actual Units load through candidates.
The full inventory comparison checks match lists, not the validity of
the repository's exception table.

### Workspace catalog

The catalog borrows the shared unit projection. K picks commands in
priority order, parses manifests, inserts unique names in lexical
order and resolves workspace IDs by binary search. The host calls
Git, canonicalize, is_file and Cargo. A completion can increase its
loan after the operating-system call and before resumption. An invalid
locate-project response now uses the K JSON diagnostic. The shared
digest still needs one buffer for the whole length-prefixed message.
Its maximum input is 25 bytes smaller than a u32 slice.

### Guard and controls

The K operation consumes the LoGuard projection, emits ordered
removals and settings, joins both product lists and appends leaf names
on opaque paths. The oracle extracts Guard::environment and its
helper from the stock tree, substitutes deterministic presence for
the two environment reads and compares Command::get_envs, including
a non-UTF-8 PATH. The all-ones thread marker causes a fallback to the
full-width count. A malformed Boolean may be a valid span. Vectors
that test only a giant invalid span missed this error.

The controls enumerate actual generated bindings. A skipped binding
must fail. Changing a successful result must also fail. A substitution
of the independent stock fixture result makes the contract pass even
when the challenged result should have broken it. The sensitivity
gate rejects that behavior. Some scalar replies, including capacity
requests, describe only the ABI. Their expected values are protocol
constants. This test cannot detect all Rust recomputation of payloads.

Independent rustc switches exercise both trapping and wrapping sums
for libtest and elapsed and CPU time. The fold works on a local total.
On panic neither the command inputs nor the published result change.
The temporary row buffer is discarded. This does not establish
equivalence of cancellation or last-owner cleanup across dispatch.

The paired count benchmark is still the earlier isolated baseline.
A linear scan remains slower than Rust. The catalog adds typed
scratch and shifts names on insert. Environment emission adds byte
copies before Command application. None of the new comparisons
times the integrated path or establishes parity.

### Command environment baseline

The guard benchmark builds and drops Command on both paths using
the same 128 field combinations. It verifies all effective variables
first. It excludes process spawning. The optimized Rust side uses
the original environment and shared_target bodies. The other side
uses the installed projection, K library and Command application.
Both run in one binary with the same external environment. The
short batch of 40 passes gave a median K/Rust ratio of 1.257. The
400-pass batch gave 1.252 across 12 alternating triples, with a
range of 0.952 to 1.545. Median drift between the two outer readings
was 22.1% on this machine. The repeated point estimates and the noise
give no basis for adoption.

The counting build reported 7,716 allocation requests and 318,339
cumulative bytes for stock versus 6,697 requests and 456,173 bytes
on the adapted side for 128 commands. This counts Rust reallocations
at their requested size and excludes foreign allocations. It measures
neither live bytes nor process RSS. The adapter creates a fresh
1,024-byte output loan per call. Reusing that storage across commands
is worth testing after the dispatch lifetime is available.

## Dispatch arrived at 2eb275736a

The original named trace missed two child cases. Each now has an
additional observation with the original fixture and the same adapter
binary. The worker values 2 and 1 and the rejected values 0 and wrong
also reach lo_dispatch_setting. The seven injected topology cases
from the original test reach lo_dispatch_processor, sampling and
readings. The fixture passes one or three outputs with CPU time 712,
elapsed time 1 and status 0 or 7. The check compares sample count,
budget judgment, charge, excess and disposition. The first hourly
request exercises operation 4. These 12 tests passed all three arms.
The original Rust test retains its assertion on the exact text and
runs real hardware detection. This clears the input replay gap.
It leaves the integrated dispatch replacement and Plan lease open.
