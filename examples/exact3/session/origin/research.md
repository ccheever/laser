# Origin group study

## Initial replay

The first replay extracts the stock observation closure and the stock
one-shot method verbatim into a small executable with synthetic counter
holders. All 32 input combinations agreed across optimized native,
forced checks, Pilot and wasm32. Both deliberate faults failed. This
isolates the read predicate and second-call suppression. It cannot show
that the writer drained or that a real observer was registered. Each
door needs one u32 slot plus the external callback.

The session slice uses the base 007 pull reader, unquote, raw UTF-8
validator and decimal writer. It keeps only a range for the last
decoded app.id until the suffix is valid. The original Value decoder
retains a whole object. This is a difference in allocation strategy.
The caller provides one ID loan and one cursor. JSON kinds in Host
operations refer to an existing session API value. K recognizes the
writer fields without cloning or deserializing that tree.

The state for a launch is a SesRequest. The paired completion must
match session, epoch, resource and serial. The transport provider
compares components. Resolve both the supplied path and the session
root since a symlink can redirect either. The carrier provider supplies
ordinary versus app-source selection. The unchanged origin-start provider
owns the worker launch, post queue protocol, close and recovery counts.
Each private worker and engine stays behind its registered Rust handle.

The check caught a staging failure when the carrier startup module was
built alone with its channel-only import. See NOTES.md. A pending slash
removed the nested loop from the path copy after Lean rejected its
cutpoint. The working implementation scans each byte once.

The primary microbenchmark measures the decision to expose a drained
publication count. Each batch alternates all 16 combinations of the
four drain predicates over one million inputs. Each arm must accept
62,500. Repeat 11 times with alternating arm order. The Rust arm
includes the original closure body over synthetic fields and inlines
its result classification. The K arm includes the ordinary generated
native status check. Neither schedules a worker. Keep the raw pairs
in bench.csv. A second instrumented binary counts Rust allocator
requests for the same Rust and native K calls. It does not measure
the separate worker or channel allocation. The K predicate performs
only scalar comparisons and has no runtime allocation path.

## Reproduction and scope

The current measurement uses compiler 3214567e and Rust 1.100.1.
[Evidence](evidence.json) records both full pins from the lane environment
and version commands. The nine-group build in [joined.json](oracle/joined.json)
used the lead's combined.joined in a scratch copy of the session layout.
The library verified with 3,591 approved and 2,348 residual sites on
each target. The separate group library verified with 108 approved
and 24 residual sites per target. The group also passed with RUST_TREE
pointing to an absent directory.

The linked experiment copies engine/origin-start's store, model,
path, refused, account, launch and run modules plus its ABI shim.
No local queue or accounting fork is used. Base snapshot 007 supplies
fields, text, radix, number, pull, JSON and checksum. Directory root
comparison comes from transport/directories and source selection
from carriers/startup. The two sibling files in vendor/session are byte
copies. The shared SesRequest and SesCompletion cross as typed imports.
The lead join uses the actual siblings. The test scaffolding borrows the
session harness's cached-tool detection and parent-only count parser.

The new local helpers replace specific std and serde_json operations.
The path scanner implements Unix components and parent lengths on
absolute byte paths. The directory driver consumes metadata kinds
and selects the next OS lookup, acceptance or refusal, checking a
missing ancestor without creating through a dangling symlink.
The caller provides path storage. SesOriginWalk tracks the prefix.
The diagnostic writer borrows path display text and builds UTF-8
messages into measured loans. The JSON scanner decodes only the
selected ID after the document finishes. The identity decision follows
the final app object and final id within that object. Existing typed
host JSON enters as key bytes and value kinds.

Typed Contract compilation, engine, plans, store, posted capability
values, OS resources, elapsed clock readings, host callback captures
and Rust trait views remain outside the group K library. Rust still
selects the initial path, converts errors and nested enum variants,
executes the operations, holds the buffers and manages the lifetime
of these objects. The earlier adapter returned early on several
failed host operations. The second pass gives those completions
to the K launch protocol. Tests cover rejected completions and
serial exhaustion. The live caller uses one private request per inbox.
The cross-group handoff still requires typed Rust objects.

## Initial comparison before the second pass

The 74 private vectors include 16 rendered messages, eight paths,
18 operation tags, 14 actual host JSON values, 17 manifests and the
fixed reason. Several rows compare std or serde_json directly.
The linked harness exercises rendered and writes through the K bridge.
It still uses std paths and serde_json for their oracle rows. The
portable replay calls K on all rows. Four guard outcomes and 32
observer outcomes come from verbatim source fragments. Tests for
private state, short loans and invalid completions complete the 90
zero-argument checks. Each passed optimized native, ASan/UBSan, Pilot
and WebAssembly. The additional native seed-37 loop checked a million
Unix paths and a million documents. It saw 346,330 invalid documents
and 217,886 nonempty IDs. On invalid UTF-8 it checks rejection, and on
other parse errors it compares the entire diagnostic including position.

The first version projected a Rust opcode before testing the shape
of the host record. Replay reported `"passed":79,"failed":5` when real
array-shaped variants were included. The external struct variant
requires an object. The nested range also accepts a two-element
sequence. The final harness retains the JSON shapes. A parent-length
fault also exposed an insufficient boundary check. Later kmutate
reported `SURVIVED host.lsrk:27` for replacing the set_token name
check with false. The added get_token case has the same length and
valid fields and now refuses that change. All 22 named K mutations
failed in the intended tests. The [sample](mutations.tsv) refused
three of three faults on each of seven implementation files, with
zero timeouts. This is a sample, so further faults could still survive.
The native omission executable caught default returns for all 21
generated bindings. The check also distinguishes an entry rejection
or fuel exhaustion from a comparison failure.

The full test programs execute natively. File hashes and actual
case names in the comparison distinguish this evidence from the
smaller all-build vector set. Some close tests intentionally run a
failing libtest child and inspect its captured text. The separate
child probe uses the same selector, environment variable and expected
finding and requires a K call. The CLI sentence-only case constructs
an Ended directly and calls cli::not_saved. It has no origin decision
to replay. That routine belongs to the commands group.

## Timing and memory

The updated [paired sample](bench.csv) has a median of 1,130,083 ns
for Rust and 1,008,167 ns for K per million decisions. The previous
sample in commit 8ba859fa06 had medians of 748,500 and 907,042 ns.
The order of the medians changed. With other builds running, the
slowest K batch took over ten times the fastest K batch. Neither
series establishes parity. The [allocation run](memory.csv) observed 937,500
Rust allocation requests for 42,187,500 bytes and no requests from
the K predicate. The counter makes the original dirty-result String
construction observable. K returns a boolean and the live adapter
constructs the error separately. This excludes K error rendering and
all worker allocation. It cannot establish a whole-session memory
saving, and it does not measure resident memory.

## Native controls

The stock and linked unfiltered exact-session targets each passed 248,
failed 195 and ignored 76. Both passed the separate hourly case.
The host-engine dependent passed 14 of 14 on both. JS carrier passed
9 of 54 on both. The complete failure name multisets matched for all
three suites. The session logs also contain ten failing filtered
child results on both sides, excluded from the parent totals. Identical
failure names cannot prove that an already failing path works.
The full controlled runs used the functions in check.sh in stages,
retaining the original stock results while rebuilding the linked
workspace. Additional calls used the same private target and restored
the original stock files before the observed-module reference run.
The full gate must exit nonzero for these results.

The live directory check exercises relative paths, regular files,
FIFOs, both kinds of dangling link, symlinks to files and the
manifest conflict before the carrier or socket can be claimed.
Omitting the K operation causes the unmodified test to fail.
The two observer runs check missing source, missing module,
refused factory and a working registered module on an app with a
collection. They see two publication attempts at clean close.
The probe's injected in-process factory avoids the missing JS tools.

## Second pass on compiler 3214567e

The requested baseline used the full driver and reused only the
unchanged mutation sample. It finished with exit 1 under the old
zero-failure gate. The control and linked failure lists were identical.
The check now validates the names with multiplicity, counts, nested
test summaries and exit status of each run. It requires successful CLI
builds, an hourly result, matching observers, the seeded child failures
and all live and portable controls. A matched baseline can pass this
differential gate. The independent integrated flag still requires
clean suites.

The largest source change removes the eight-word Rust host field
array and Rust's knowledge of which fields and sequences to keep.
A SesOriginHost owns those projections. It asks for range children
only on admitted token records. The adapter iterates the existing
Value by reference. It never decodes a host Record. The oracle uses
the pinned session-host Record decoder, including untagged StyleChange
and optional DialRange, on two million generated values. Of these
647,390 were valid edits. The initial 5,000 iterations checked 10,000
host values and found 3,238 writers.

SesOriginWalk owns the operation, normalized prefix length and leaf
flag. It requests a follow, a link inspection or an existence probe,
and walks directly to the next ancestor. An exact-capacity mutant
survived the first directory sweep. Changing the guard on the
normalization result from greater than to greater than or equal
refused a path that fills the buffer. The new eight-byte input fills
all eight bytes. The identity call now parses, selects the final ID,
compares the compile value and constructs syntax errors in K. A
SesOriginRead tells the adapter what to publish. Startup failures
return through the launch pump, which selects the original error,
the parent-directory diagnostic, the writer refusal or the silent
launch finding. The static fixed reason now comes from the K
constant sentence at build time. The adapter has no OnceLock cache.

At each generated origin binding a smoke comparison has a fixed
input and independent expected answer. In addition to skipping the
call, the harness perturbs the native result before the binding
returns it. A separate rustc build for every entry still calls the
library and then substitutes its expected Rust answer. It passes
the positive example but hides the perturbation. The gate requires
this loss of sensitivity to be detected for every substituted entry.
These checks cover individual generated bindings. They do not prove
that every generic Rust trait method in a downstream crate has been
replaced. The separate live omission probes still cover the Rust
module entry and the data-directory caller.

The mutation cache hashes the exact implementation, directly imported
local providers, session types, every vendor file, rendered test
bodies including vector data, compiler pin and trial rows. Unchanged
baseline trial rows retain their original pin. Changed files get new
runs. The group has no floating-point parameters. Millisecond
conversion wraps explicitly after truncation just like the Rust
u128-to-u64 cast. No overflow setting is inferred from debug assertions.

The original observer fixture had matching identities. Returning
the default success row in place of ses_origin_read went undetected
in that fixture. The added generated-manifest conflict makes this
shortcut fail. Stock and linked now agree on all five outcomes and
all three live observer shortcuts fail. The separate directory
shortcut fails the pinned invalid-path case.

## Completing the closed.rs replay

The commands group has no published CLI module in this checkout.
The probe extracts the test's said closure and all its numeric calls
from the pinned test body. The Rust test stays unchanged. The two
private Rust builds must emit the same five tuples and vectors of
message strings. A local test-only K formatter uses a three-row array
for refused, unconfirmed and unanswered edits, then base_padded for
counts and timeouts. Exact, short and invalid loans are tested. The
final CLI group will own the full finding type and its metadata.

The integration merge replaced the transport provider with a paged
component scan. Origin now imports SesTransportRoot and its cursor
and feeds it complete pages up to the binding limit. K asks for the
initial destination lookup and the optional canonical root. The Rust
adapter dispatches those requests. The reduced trial included 5,000
generated root comparisons with pages of 1 to 32 bytes. Replacing
the provider changed the staged test library and invalidated every
previous mutation key. The earlier trials remain in git history.

## Observed collection lifecycle

The earlier adapter initialized a Rust slot to one when the writer
opened. K now issues an opening record only after both startup
guards pass. Binding moves its slot to the door. A failed start
consumes the opening once, asking the host to send the error on
Ready. A successful start consumes it silently. Taking the door
clears its slot and action before entering the supplied callback.

The generator reuses the unmodified source guard, one-shot method
and drain predicate harvested by the driver. It compares two reads
on every admitted door. The reduced run exercised 5,000 starts and
1,407 doors. The host still moves a captured Rust closure and a
writer into the worker. This is an open set of caller-supplied
bodies. A finite tag cannot encode those captures.

The final observer change affected the observer tests, the combined
mode test and the startup message guards. The sample was rerun for
observed, policy and message in a staged copy. The full check reused
those results after confirming identical source, vector, test,
provider and trial hashes. All five omissions failed in the live
registered observer. The two extra omissions cover binding and
ready refusal. The path test independently rejects a missing lookup.

## Independent audit on 31a620780c

The sibling comparison reproduced the reported failure before K ran.
The refreshed directories and startup fragments match their integrated
providers. The portable driver carries only the carrier engine selector
into scratch and imports the shared root decision record. The production
join calls both groups in place. The group needs no generated Rust source
to assemble the K library.

A nonzero mutation command used to mix a staging failure with a killed
mutation. Now the driver checks the status, entry, test inventory, arm
completion and count of actual failures before writing a list of names.
An empty list is a pass. The verifier requires both baseline receipts
and follows each fast success to its full receipt. An exception, missing
receipt or timeout cannot certify a mutant. An unchanged baseline failed
in practice while the new exponent regression was red, so that attempted
sample stopped before seeding. The changed joined parser invalidated
the previous input hashes.

The standalone binding builds now have a corresponding linked session
probe. Returning the expected result after calling K can preserve all
positive tests. For that reason the negative control corrupts the
result in transit. The stock checked_app_id supplied after the call
conceals the failure on the original invalid identity test. The driver
requires a failure under the challenge without that override and a
pass with it. The temporary stock code runs only in the negative build.

## Paging a manifest

An input spanning 2^32 bytes failed at the generated binding before K
saw the first byte. The original Rust reader loads a String. Keep its
UTF-8 validation and OS errors in the host. The new reader scans that
string by byte window. A page keeps at most eleven unconsumed bytes for
a pair of Unicode escapes. Long strings, keys, whitespace, numbers and
containers continue through a SesOriginPage and the same 135 words of
stack. The stack stores container kinds instead of retaining references
into an old page. The parser retains the leading decimal significand and
scale for overflow decisions and reuses the base numeric reader near
the binary64 limit. It compares decoded keys, discards superseded ID
fragments, and returns wide byte-column and line counts on errors.

The first reduced comparison passed but the large one stopped on this
41-byte prefix.

```text
{"app":{"id":"first"},"a\u0070p":{"id":1e
```

At EOF Rust reports an unfinished value. With a following comma it
reports an invalid number. The fixed replay covers both and an incomplete
fraction, including the two exponent signs. The same million inputs then
matched, including refusal strings. A second scratch comparison varied
numeric and escaped terms, container prefixes, delimiters and malformed
suffixes over a million cases and found no disagreement between the
paged and single-loan readers. The wide test streamed 4,295,032,734
logical bytes with one long string and a final ID of `done`. The wide
test does not measure the Rust heap for a file of that size.
