# Session web study

## Measurement rule

The workload is receipt-key validation and construction of an owned
Result over two valid keys, one malformed key and null. Alternate Rust
and K first over eleven pairs of 100,000 calls. Report raw elapsed
nanoseconds and the output payload bytes allocated in each arm. Both
arms use the same Rust Value input, own one String per answer and drop
it immediately. K has a 96-byte staging array in the FFI caller. The
timer includes conversion across that boundary. Compare individual
answers before timing. No claim about full browser performance follows.
The first reference build had -Cpanic=abort. A rustc harness using unwind failed with
"the crate exact_session_host requires panic strategy abort which is incompatible
with this crate's strategy of unwind". Compile the harness with the same
panic setting. Tests use Cargo's unwind profile.

The first differential compared 53 Rust results and one million generated
inputs. A length mutation failed the replay. The first timing medians were
3,536,125 ns for Rust and 3,042,792 ns for K. This initial run could
select a host serde_json artifact. The current check selects optimized
target artifacts explicitly and supersedes that measurement. Capacities were 64, 64, 69
and 69 bytes in each arm. These are output capacities, not peak RSS.
No speed conclusion follows from one section on a shared machine.

## Build transitions

The receipt header records the key split and step count. Input handles
keep the original file and range together. K selects which handle to
publish, copies the keys and names and orders rebuild and reuse. The
Rust projection retains the target and converts slots to host types.
The old extent comes from session/host's host_changed. Its source,
writer and dependencies are vendored unchanged. The join selects only
reachable declarations. The full host stage reader uses a retired
base_json_number entry point. Unrelated host entry points stay out of
this library. Base files come from snapshot 006.

## Host and inverse checkpoints

The oracle appends a probe to an unedited copy of the private Rust
module. It sends the same fixture completions down Bun pipes for the
reference and adapter. Results include every request and receipt, the
sequence of offered IDs, erroneous acknowledgements, the build before
and after adoption, replay cancellation and a retry of a refused reload.
A regular browser remains necessary for DOM, navigation, event,
concurrency and lease observations. The pipe fixture does no networking.
It uses synthetic listener numbers in an isolated registry.

A second path renders the reference vectors into K tests. It compares
receipt bytes, ordered step projections, range outputs, manifest pin and
lookup decisions, capture results, offer counters, splice bytes and
parked revisions. The complete JSON traces are compared only at the
native boundary. Coverage counts a browser test file only when every
case runs against K. None of the eight files under tests meets that rule.

An accepted inverse needs an authored graph, a selected design, overlays
and a compiled plan. The vendored session/host splice and digest own
the preimage checks. The source index and shifts are now vendored
from session/sources. The session editing group and the static web
Design implementation still lack a K plan builder. The controller requests these
operations and retains handle indices or asks the driver to retain the
typed result. The driver still constructs and stores these objects in
Rust. It also projects diagnostics and the serde Record and Answer
representations. These are limits on the two partial production rows.

## Control bytes, restarts and host operations

The browser helper sends one JSON reply per line. The K driver calls
the vendored session/host reader for the first newline and 16 MiB cap,
then reads control fields with the base pull parser. Duplicate keys take
the last value. Nested fields outside the current capture do not count.
Its fifteen output words carry the parse error tag, recovery and
acknowledgement flags, stale and missing indicators, string presence,
and the optional capture and its two ternary fields. The adapter still
decodes the full Value for the payload and serde error text. Control
commands use the host writer with base quoting and decimal formatting.
The native trace caught an adapter bug where the successful handoff
sent {"finish_replay":false} instead of {"finish_replay":true}. It now
checks every control byte, including the newline.

The K block is caller-backed to cross the generated ABI. Live offer
revisions and the replay bookmark are private to one block. Inverse
data flows through a single typed offer slot. K requests acceptance,
source update, shift retention or clearing, revision update and final
acknowledgement in that order as applicable. External object storage,
allocation and destruction still belong to Rust. Its callback also
performs work between K's park and restore operations. A direct callback
type produced LSR0005, and a record retaining a borrowed slice produced
LSR1001. The lane blocker file has minimal reproducers. These limitations
do not prohibit caller-supplied storage or explicit completion requests.

Local stand-ins are the sw_* controller functions, the narrow control
JSON reader and writer, and the borrowed input and object handles in
place of the full typed session objects. There is no substitute graph
compiler or dummy successful publication. The native harness calls
the original session and static web dependencies for those operations.
No frozen types file was changed. The base snapshot and the selected
session/host and SHA sources are verified byte for byte by the check.

## What the checks establish

The adapter is built by replacing private bodies only in a scratch
copy. Each edit searches for its pinned anchor. The original build
and lookup test sources are copied verbatim. The other test modules
resolve from the Rust tree. Of 68 unit tests, three conformance tests,
ten CLI tests and nine studio board tests compiled, only six unit
tests can run here. The first change-range unit test invokes the Rust
host directly. Two inspection tests exercise static web. The remaining
three depend on the K build or lookup call and fail under deliberate
adapter elision. The range vectors separately replay the host algorithm
in K. No full browser test file is marked replayed.

The adapter comparison covers the native public and private operations
in the pipe fixture. Replay on all three K arms and on Wasm compares
only the portable projections, including private transition and misuse
checks. Generated comparisons are native only. The initial runs covered a
million inputs each for key, session ID and manifest. The generated checks use Rust predicates for
the latter two. They do not launch a million helpers. The stock lookup
and pipe fixtures separately exercise the actual crate.

## Faults and failed checks

The first build audit accepted a mutation that retained a previous key
on launch. A test now lends exactly the fresh key capacity. The first
lookup audit accepted two changes to the browser subtree flag. Added
duplicate and unrelated sibling keys. Offer exhaustion initially
returned zero but could reset the issued ID. The refusal test now
checks both result and stored ID.

An injected parser fault ignored a sticky parse error and looped on
the native arm. I terminated that run and bounded the loop by the
input byte count. Another sample accepted four changes involving
unknown capture fields, a capture outside the root object, a nested
capture key and delayed detection of array EOF. Tests now cover all
four. The last case checks both the parse code and the attempted pulls
so a slow refusal is observable. During development a harvest linked
the earlier parser with these new assertions and reported 18 passed,
2 failed (test_sw_bad_reply and test_sw_nested_capture). Rebuilding the
library and tests together passed all 20.

The first native linker rejected the SDK's libm.tbd as malformed.
The Darwin-only linker override and the minimal case are documented in
the lane blocker file. The Rust harness initially linked two different
serde artifacts. Cargo also replaced older rlibs between build and test
profiles. An exploratory cached-path run failed with "crate ibex_vm
required to be available in rlib format" and another with "no such file
or directory" for libexact_trust and libring. The check now uses a
single fresh Cargo test --release --no-run artifact list for both
oracles and the original test binaries. A missing CARGO_TARGET_TMPDIR
during direct rustc test compilation is now supplied in scratch.
The initial pipe fixture waited after Close. It now exits when that
record has received its answer.


A further mutation treated a string value as a member name. The input
`{"x":"typeCapture"}` now has to leave capture absent. That fault
failed test_sw_key_not_value in all three arms. A run launched before
the sampled audits finished also failed with `FileNotFoundError` for
`oracle/audit/receive.tsv`. The old check required matching logs from
development checkpoints. The independent audit showed why this was
insufficient. The default check now creates each sample from scratch.

## Previous measurement and scope before the session merge

Across eleven pairs of 100,000 owned receipt results the median was
4,003,250 ns for Rust and 3,337,542 ns for K. See bench.json for every
pair, including the outliers. Both sides requested capacities of
64, 64, 69 and 69 bytes for their four outputs. K used an additional
96-byte caller buffer. This only measures the receipt path and result
storage. Browser startup, live graphs, allocator overhead and maximum
resident memory are outside the measurement.

Of the 291 vectors, 193 rows come from the native module probe and
98 from the receipt, change, control-field and chunk harness. The probe
includes three checkpoints, an ordinary recovery retry, and a forced
pipe EOF during another reload. The latter replaces the helper, then
moves from its ready listener to port 65532 at revisions 4 and 2.
No real listener was opened. The tests do not establish browser timing,
concurrent ownership, or DOM and JavaScript conformance.

Two sampled restart faults survived. Both extend the less-than-six
branch to include six, after the preceding equality branch has already
returned for six. The exhaustive transition table covers all defined
requests and failed completions. mutation-survivors.tsv records both
equivalent changes and the reason neither can be observed.

The first parser audit’s final sample refused all 40 changes. Across the nine files,
358 of 360 sampled changes were refused, with the two equivalent restart
survivors above. That replay adds the value-as-key check for a total
of 21 tests. Lean approved 508 sites. The remaining 186 retain checks
at run time. The local origin was still up to date at the second merge.

After consolidating the two Cargo builds, the first end-to-end check
failed with `KeyError: 'integration_attempt'` before running the linked
Rust tests. The harness now initializes that evidence section before
collecting the unit results.


## Updated compiler and integrated source index

Merge 152755a37 brought in the session sources lane. Its K and adapter
files are vendored byte for byte, as is the frozen session types file.
The check verifies their identity before selecting declarations. The
graph index and Shift replace the earlier local boundary. File loading,
contract discovery, typed plans and diagnostics still involve Rust.
The joined program rejects duplicate declarations before Lean checks
unresolved names. The old K had only literal eq_at needles. The new
source code compares revisions, source snippets and raw file digests
dynamically. Tests distinguish equal-length unequal strings, duplicate
anchors and two distinct invalid UTF-8 files. The raw bytes must produce
different revisions even though neither is valid text.
The signed delta test checks both directions and a neighboring i64
canary. Forty-eight identity movements compare original and adapted
Rust, then replay the ranges, revision bytes, flags and stale results
through K. No f32 arithmetic or large local arrays were found.

The adapter projects candidates into tags for replay, source, token and
inverse. A K request selects the borrowed claim slot before any writes.
A denied claim does no I/O. A write or flush error still goes through
offer cleanup. The fixture checks a failed stage, a successful stage
followed by a refused claim, and a missing style target. K chooses the
first matching source overlay and omits the root for design reload.
Path equality comes from the platform. The two short programs in repro
exercise the remaining data boundaries. An accepted splice can still
fail contract compilation. Two replies with identical control bits can
carry different Answered variants. The complete typed envelope codecs
and checked plan compiler remain Rust dependencies.

The first overlay compile reported “expected BTreeMap, found Vec”.
The read_session projection now collects the K-selected rows into the
required map. The first omission harness used u32 instead of i64 for
the step name length. Another harvest mistook a two-element locate
row for a receipt and failed with a Python TypeError. The receipt
reader now checks the Result tag. Omitting launch causes the stock
checkpoint assertion to report “The inputs for the launch publication
changed”. The check requires an earlier changed trace row and that
specific failure. Unexpected exits still fail the check.

The first new undo sample accepted a fault that published a range after
a rejected splice. A sentinel range now has to stay intact. All 40
sampled undo mutations then failed. The carrier sample changes a field
that transport never reads. Both earlier restart survivors also remain
equivalent. The file and line arguments are in mutation-survivors.tsv.


## Measurements before the independent audit

The native oracle has 345 vectors, including 247 rows from the module
probe and 98 from the standalone Rust harness. Original and adapted
trace bytes agree. Each of ten independent omissions in the adapted
driver changes the observed trace. The skipped launch also fails the
checkpoint assertion. The six permitted Rust tests still pass. The
other 62 unit cases, three conformance cases, ten CLI cases and nine
dependent board cases were compiled and listed only. The lane forbids
the hardcoded /tmp writes and browser network activity these suites need.
No rung 3 credit is claimed.

The paired generators run one million inputs for each of fifteen entry
points. They share inputs across related functions. The groups cover
receipt keys, IDs and manifests, then reply fields, package names, chunks,
splices, changed ranges and shift construction, then control commands,
reopen tables, port labels, revisions, graph selection and listener
selection. There were 402,088 invalid replies and 254,465 refused splices.
The splice generator also compares public error bytes. Rust predicates
and serde provide the grammar and formatting reference where the original
logic is inline. A separate pipe driver compares the original Rust
implementation. The generated inputs are not separate browser sessions.

The pre-audit receipt benchmark measured median times of 3,498,458 ns for
Rust and 3,005,167 ns for K over eleven alternating pairs of 100,000
owned results. Both arms returned capacities of 64, 64, 69 and 69 bytes.
K also used a 96-byte staging buffer. See bench.json for the raw samples.
This is a receipt-path baseline only.

The pre-audit ./check.sh run with LANE_ROOT unset passed 29 tests in each of
native O3, ASan/UBSan, Pilot and Wasm. Lean approved 713 sites and left
362 checked at runtime. All 30 named mutations failed the suite. Across
the nine sampled logs, 357 of 360 mutations were refused. The remaining
three equivalent changes are documented. A separate K-only check passed
with no Rust tree and disposable build and compiler cache directories.

## Independent audit and inverse lookup

[The audit response](AUDIT-RESPONSE.md) describes the three findings.
The old receipt probe accepted the Rust fallback with 15 differing
rows. After moving the fault to the ABI result the same scratch driver
failed with `receipt: adapter ignored the changed K result`. Requiring
that failure on each run makes this false positive reproducible.

Sampling the manifest reader exposed a hang when a mutant ignored EOF.
The reader now checks that each pull advances. A stalled cursor and a
malformed event have distinct results. A root array containing a browser
object caught an incorrect initial subtree flag. A root string of exactly
64 hex bytes catches a spurious pending digest. A valid browser object
followed by an unrelated sibling catches an unconditional reset. Boolean,
numeric, array and object digest values exercise the nonstring path.
The equivalent change that always tries to unquote still refuses them
because the first input byte cannot be a quote.

The integration at 0b618a2e6 supplied Forma's grammar, lexer, packet
and declaration index. The inverse operation now counts lines, parses,
resolves an unambiguous name and copies the original author value in K.
The role dictionary is read from contract_lower in Rust. All workspaces
are lent for a single call. The output length distinguishes an empty
value from a missing or ambiguous value (-1) and short storage (-2).
A first sample accepted removal of the parse failure check because
declaration lookup normally failed too. A malformed input with no index
space must report -1 before it can request more storage. A second change
gave the line counter one scratch word. It needs six to store even one
row, so neither capacity publishes a row.

The native comparison uses exact_session::edit::restored_token_value as
the oracle on a million generated inputs plus 18 fixed cases. Variations
include duplicate names, token and dial qualifiers, CRLF, truncation,
insertion, Unicode and absent declarations. An equal-length different
role spelling tests the dynamic byte comparison brought in by Forma.
The adapter has no Rust restoration fallback. Design construction,
checked plan compilation and publication still require Rust.

## Rerun at compiler 91ed8193

The default check passed on macOS arm64 with Rust 1.100.1 and Exact3
fa6a2bcc. The environment supplied a newer compiler than the update 4
pin named in the request. The benchmark and the full run have identical
source hashes and pins. A separate K-only build passed with RUST_TREE
pointing to a nonexistent path and no lane, target or cache variables.

* All 378 Rust vectors matched, including 280 native trace rows. Receipt
  perturbation changed 18 rows, including all three direct observations.
  The negative control failed as required. Each of the nine omissions
  also changed the trace. Six original tests passed and bypassing build
  and lookup failed three. The remaining integration limits are unchanged.
* Each of the fifteen earlier generated comparisons and the new restoration
  comparison ran a million inputs. Related operations share inputs.
  There were 402,088 invalid replies and 254,465 refused splices.
* The joined source had 217 declarations, no duplicates or f32 operations,
  four dynamic byte comparisons, one signed wide slice and at most 608
  bytes of local primitive arrays per function. Lean approved 1,087 sites
  and left 767 runtime checks.
* All 32 tests passed on native O3, native ASan/UBSan, Pilot and Wasm.
  The suite refused 49 named faults. Both equivalent reviewer changes
  passed. The fresh samples refused 395 of 400 changes with no timeouts.
  The five equivalent survivors are two in restart and one each in
  carrier, lookup and restore.
* The eleven paired receipt samples in bench.json had medians of
  4,031,333 ns for Rust and 3,266,708 ns for K per 100,000 owned results.
  Output capacities were 64, 64, 69 and 69 bytes for both. K also used
  a 96-byte staging array. No browser timing or peak memory was measured.

## Follow-up review at compiler 335a4d45

The [response](AUDIT-RESPONSE.md) covers the integration failure and
the two gaps in test coverage. No incorrect result in the unmodified
implementation was reported. The stale copies produced
`AssertionError: vendor/host/stage.lsrk` here. After copying all four
files from b6a8643bd, the K-only check passed and the join still had
SHA-256 e875b626588c5caf3794649a6d62cedc9a7c4064542e66a932c3284dc59d7ca0.
The changed host declarations were outside the reachable program.

The old launch, edit and reuse probes could only show that project was
called. Both seeded Rust substitutes produce the correct nine records
on the original inputs. Each substitute now has to fail the observations
for the fields it replaces. These observations run in separate processes
so a changed previous publication cannot contaminate another case.
Changing one returned key in a sequence can affect later operations.
The comparison therefore checks the full prefix through the changed
record. The trace also tests bypass of the restored value and substitution
of zero for the live applied revision.

The two manifest faults passed all 32 old tests in scratch. Adding the
eight Rust fixtures made each fail test_sw_lookup in the same three
arms. The new generator keeps duplicate keys in the original text and
can place a valid digest next to another candidate, including one in
a child array. Status 2 represents a parse refusal. Status 1 represents
a parsed document without a usable pin. Successful results compare all
64 bytes. The generator retains a separate million byte-edit cases.

### Storage and callbacks

The generated native binding lends one SwSession to K by mutable
reference. Its 12 u64 fields occupy 96 bytes. There is no second
Revisions value in Web or Offer and no separate offer ID or replay
flag. K can park and restore distinct applied and presented revisions
and the opened bit. The test initializes every storage word to a
different nonzero value and keeps a canary after the block. The original
twelve-word interface reaches sw_advance through a compatibility wrapper.
The driver still holds the close flag used for child teardown and the
published and pending Rust objects. The new session sample admitted
`last<12` changed to `last<=12` in sw_start. An earlier return handles
12, so both versions make the same request for every input.

A callback parameter on a public K function still reports
`[LSR0105] function parameters require a private function. Export a wrapper with a concrete target`.
The external replay closure may capture a host and call back into Web.
A private K function parameter must instead name a known K target.
The session keeps its checkpoint while the host executes the closure.
A stored Slice[u8] field still reports LSR1001, so Rust retains the
checked plan and owned strings in the offer through the later decision.

For undo, the K table contains each role's system bit, byte length and
name in schema order. I used the integrated schema spellings and checked
the resulting bytes against the Rust vocabulary. Only the Rust oracle
now reads contract_lower::forma_vocab for this operation. The table
is committed and compiled in K-only mode. The six new Rust cases
distinguish an ASCII-folded role, a prefixed role, a CSS system name
and qualified token names. Removing the role table from indexing fails
test_sw_restore. The checked compiler, publisher and wire types remain
the dependencies described in the coverage table.

### Wide input boundary

The receipt adapter lends at most u32::MAX bytes. Every wider input
therefore reaches the same K length rejection before any bytes are
read. The comparison did not allocate a four-GiB string. The full
before/after source range calculation and combined publication buffers
still require individual u32-sized loans. The reviewer checked 64 MiB
on Linux. The lane has no evidence for larger-than-u32 source buffers
or publication loans. This limit also applies to the typed integration.

### Clean-clone measurement

A fresh local clone of 1ef0d6c66 included the integration branch through
b6a8643bd. The run used macOS arm64, K 335a4d45 and rustc 1.100.1.
I removed the lane variable for both the full check and benchmark. The
Cargo dependency cache was warm. The clone had fresh session-web outputs.
The separate K-only run used disposable caches and no available Rust tree.
The tested implementation and harness bytes match the handoff checkout.

* The joined program had 220 declarations, zero duplicates, four dynamic
  comparison needles, no f32, one signed wide slice and a maximum of
  608 bytes of local primitive arrays per function. Lean approved 1,077
  sites and left 767 runtime checks. The library and benchmark share the
  same source hash and Lean counts.
* All 392 Rust vectors matched, including 294 native trace rows. Each
  of the sixteen comparison targets ran one million generated inputs.
  Manifests also ran a separate million structural cases. The counts
  include 402,088 invalid replies and 254,465 refused splices. Related
  targets share inputs.
* All twelve individual adapter probes changed the trace. Changing the
  receipt affected 18 rows, replacing the live applied revision affected
  45 and bypassing the restored value affected 14. The 17 key and 13
  status changes were visible in their individual records. All three
  Rust substitutes were detected.
* All 33 tests passed on native O3, ASan/UBSan, Pilot and Wasm. All 76
  named faults failed, including all 26 follow-up mutations. Two prior
  reviewer equivalents passed. The ten fresh samples rejected 394 of 400
  faults with zero timeouts. Six sample equivalents have explanations
  in mutation-survivors.tsv. Six linked original tests passed and three
  failed under deliberate bypass. The compiled inventory remains 68 web
  unit, 3 conformance, 10 CLI and 9 Studio board tests.
* The receipt medians over eleven pairs of 100,000 owned results were
  3,967,250 ns for Rust and 3,323,834 ns for K. Capacities were 64, 64,
  69 and 69 bytes for each arm, plus the 96-byte K staging array. The
  raw samples in bench.json show substantial variation on this shared
  host. They measure neither browser throughput nor peak resident memory.

## Update 7 baseline and wire ownership

The first merged baseline stopped with `AssertionError: vendor/host/lib.lsrk`.
The session source adapter's index.rs and install.py were also stale.
Before editing the implementation I checked out the previous complete
handoff 9dd00c5d4 in a lane-local scratch clone. With K 3214567e,
the same joined source went from 1,077 approved and 767 residual to
1,079 approved and 765 residual. All 392 vectors, 294 trace rows,
33 tests on each of four execution modes, 76 named faults, two
equivalence controls and six linked tests passed. Three deliberate
unit bypasses failed as expected. This baseline retained the ten
335a4d45 samples under their original compiler pin. I then refreshed
the host and source adapters, paths.lsrk and the session lead's
source path and index definitions from the merged tree.

SwPayload keeps all five optional u64 values, three UTF-8 byte spans
and the unit answer discriminant in a single 112-byte generated record.
The pull reader validates the line and K decodes strings at their
original offsets in a second loan. A repeated key replaces even an
earlier well-typed value. An extra Result key cancels the unit case.
The driver still constructs a serde_json Value for messages whose other
fields are needed and uses the host decoder for non-unit answers.
The million-case differential compares both metadata and the typed
unit result. Changing the applied revision in the adapter must change
the trace. The old control-only example in repro/lib.lsrk now has a
positive counterpart in oracle/payload.lsrk. repro/complex.lsrk shows
why this still leaves src/lib.rs partial.

The initial sample refused 35/40 payload changes. Two survivors accepted
unknown unit answers. Added the strings "port" and "other" to exercise
root-key shadowing and an unknown short variant. Three equivalent changes
are documented in mutation-survivors.tsv, including the extra EOF pulls
that cost time without changing an answer.

## Inverse overlay ownership on Update 7

The compiler accepts the lead's shared SesSourcePath and SesSourceIndex
rows. The source loader keeps the lead's index adapter byte for byte.
The web undo adapter lends raw path bytes and row offsets. K joins Unix
paths, compares the selected design, locates the first matching source
in input order and chooses which text to replace. The checked compiler
still needs the original PathBuf and String pairs. The new shared
SesDesign describes a retained name index and cannot build that plan.
The successful inverse and the malformed one both use this projection.

The first path generator build reported E0505, "cannot move out of b
because it is borrowed". The fixture now clones the stored path to keep
the comparison borrow alive. The first bypass run stopped at the probe's
prediction that a malformed splice would become a successful plan.
Instead, discarding K's replacement changed the invalid_plan diagnostic
in row 204 and led the following valid inverse to fail with "app.contract
changed during preparation". The gate requires that exact failure, the
unchanged prefix, a different row 204 and the following expected inverse.
The positive run still requires byte equality on all 294 rows.

The test reports use version 2. Require the one requested path, complete
status, zero entry errors, matching per-test totals, zero fuel exhaustion
and agreement between ok and process status. The selective sweep verifies
the previous sample receipts and the old rendered tests plus their input
vectors by SHA-256. The six added tests exercise the new projections and
the remaining ownership boundaries. See repro/browser.lsrk for the two
external operations that prevent the full browser fixture run.

The first overlay sweep refused 39/40 changes. An unconditional lookup
also marked a match on the design path. The final overlay rows stayed
the same because design replacement skips the first row regardless.
The replay now checks the returned match bytes after source and design
operations on the same storage.

## Verification on the integrated Update 7 tree

The second merge took origin/port/exact3 to 03cc742837. Its session
notes still require the checked compiler views. The new shared design
name index does not supply the missing builder. The following results
use K 3214567e and unmodified Exact3 fa6a2bcc, rustc 1.100.1 on macOS
arm64. The isolated k-only run also passed with the lane and build
variables unset and the Rust tree pointed at a missing path.

* Lean approved 1,160 sites and left 815 residual checks. The joined
  source has 239 declarations and no duplicates. Five byte comparisons
  use dynamic needles, including ses_index_same. There is one signed
  wide slice and no f32. The scan's maximum primitive array count is
  608 bytes per function. sw_payload has 544 bytes of primitive arrays
  and another 104 bytes in five 16-byte and three 8-byte record slots.
  This accounts for explicit arrays only.
* All 392 vectors matched, including 294 adapter rows. Of one million
  generated payloads, 53,600 decoded to unit answers. Of one million
  generated path cases, 799,611 replaced source text and 200,389 used
  design overlays. The previous million-case groups also passed,
  including 402,088 invalid replies and 254,465 refused splices.
* All 39 tests passed separately on native O3, ASan/UBSan, Pilot and
  Wasm. The check rejected 82 named faults. Two reviewer equivalences
  passed. All 14 adapter probes made observable differences. Nine build
  records exposed 17 key fields and 13 statuses. The receipt, key and
  status substitution controls detected all three Rust fallbacks.
* The new samples refused 40/40 overlay changes and 37/40 payload
  changes. The ten unchanged implementations retained 394/400 from
  335a4d45. The nine survivors have documented equivalence arguments.
  No timeout counted as a refusal.
* The binaries listed 68 web units, three conformance cases, ten CLI
  cases and nine Studio board tests. Six linked units passed and three
  intentionally bypassed units failed. No full browser or board run.
* The benchmark and check have the same source hash and pins. Eleven
  pairs of 100,000 owned receipts had medians of 3,696,917 ns in Rust
  and 3,206,959 ns through K. Both sides returned capacities of 64,
  64, 69 and 69 bytes. K also used a 96-byte staging array.

The staged repository gate passed after each implementation commit's
changes. One final rerun hit the global 60-second budget during LLP
metadata validation with "spawnSync python3 ETIMEDOUT" after all
22 budget regressions and the issue check passed. Retried unchanged.

## Audit of aa4e82d684

The integrated k-only build reproduced the reported
`AssertionError: vendor/shared/source_index.lsrk`. The lead had exported
ses_component. I copied the shared file without edits. The byte check
still runs. The six base files already matched snapshot 007.

At a three-byte simulated loan limit the original change adapter panicked
with "called Result::unwrap() on an Err value: OverflowTrap". A one-MiB
window is now the ordinary crossover. K retains logical u64 offsets,
walks the shared prefix and suffix, and rounds the old range at UTF-8
boundaries. Only position counters wrap as in the optimized host. The
K tests exercise exact capacities, short or wrong loans, an unknown
phase, both kinds of counter wrap, and positions beyond 2^32. The host
lent a repeated one-MiB page through 8,195 requests to scan a virtual
4,294,967,297-byte edit. The mismatch after byte 2^32 yielded [1,1,1,2].
This is a direct large K scan with an analytical expectation. The
differential against unmodified Rust uses one million generated pairs,
120 short boundary cases and a pair crossing the production window.
The receipt, launch, edit, reuse, relaunch and change adapter entries
are enumerated before the Rust substitution check. One-byte windows
must preserve every native trace row. Skipping the initial window
request or a later feed must affect the result independently.

The prior ten samples had an incomplete input signature. After the
shared source refresh and new test groups I used kmutate --fast with
two workers on all 13 implementations. The targeted Wasm replays
rejected 495 changes. The complete native and Pilot runner rejected
another 16. The nine equivalents match mutation-survivors.tsv and no
fault timed out. The next run read the pinned current-compiler samples
from oracle/sweep-cache.json. The old SW_PRIOR_SAMPLES override is gone.
The check changes each of nine inputs independently in scratch space
and verifies that none retains the original signature.

The full run on aa4e82d684 with these corrections completed all 100
named refusals on the targeted stage and both equivalence controls.
All 41 tests passed on optimized native, native sanitizers, Pilot and
Wasm. The 392 vectors and 294 trace rows matched. Six linked tests
passed and three bypasses failed. Lean approved 1,175 sites of 2,005.
The receipt benchmark used the same join and pins. The median of 11
pairs of 100,000 results was 3,454,375 ns for Rust and 2,928,334 ns
through K. Output capacities remained 64, 64, 69 and 69 bytes in both
arms, with 96 more bytes of staging in K.

## Direct control replies

The post-audit lib.rs pass removes construction of a Rust JSON tree on
every successful read. The carrier retains the validated byte line until
a nested host type or canonical error rendering actually needs it.
The generated reply comparator includes the real adapter with a local
serde_json::from_slice that panics if it is invoked. Each case starts
from an empty SwPayload and an independent text buffer. The test checks
the returned raw line, numeric fields, decoded spans and the three unit
Answer variants against the normal K call and Rust reference. Complex
Answer, Reopened, editReloaded and outgoing Record types still need
host serialization. The checked web token policy returns a decision
code but cannot create a checked publication. Both source rows remain
partial. No K mutation input changed in this adapter-only pass.

The first fresh checkout of 3f547fe049 failed while compiling the
original units. Rust reported E0308 at tests/support/carrier.rs:196,
"expected Value, found Vec<u8>". The raw test probe reads arbitrary
JSON through Web::read. It keeps that private interface under cfg(test)
and decodes the result of read_line_bytes, the same K-backed read used
by all seven production calls. None of the Rust tests changed. A focused
rerun compiled the 90 listed tests, passed six linked cases and saw the
three expected failures with calls bypassed.

A fresh local sparse checkout of e8c635a23c passed k-only with no Rust
tree and empty build caches. With the lane's existing build caches and
LANE_ROOT unset, the full check and benchmark passed. Only evidence.json
and bench.json changed in the clone. All 1,000,000 generated direct
reads passed, including 53,600 recognized unit answers. The run matched
392 vectors and 294 adapter rows, passed 41 tests in each mode, refused
all 100 named faults and passed both equivalence controls. It verified
all 13 current-compiler sample receipts and rejected nine altered input
manifests. Six original linked tests passed and the three bypasses
failed as expected. The source digest, 1,175 approved sites and 830
residual checks agree across runs. All 13 coverage paths occur once
in the integrated port.

The final receipt medians were 3,446,292 ns for Rust and 2,938,250 ns
through K per 100,000 results in 11 pairs. Capacities and staging were
unchanged. These timings vary with machine load. The full browser and
dependent suites remain blocked by fixed /tmp paths and TCP listeners.
