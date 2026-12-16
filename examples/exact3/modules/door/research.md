# Module door study

## What the evidence measures

The oracle starts with the five CallOrigin values in the spoofed activation
test. It widens to the door schema fixture, scopes, byte arguments, replies,
leases, handles, views, sessions and all three stream policies. The
differential uses the pinned Rust crate. The two original test modules
are byte-identical in the integrated build. Both the reference and the
adapter are built in a disposable copy with Cargo offline and locked.

The [vector file](oracle/vectors.txt) records 57 stateful cases with
1,765 steps. Each step carries an operation number, expected result and
arguments. The projected rows have local dictionary slots and indices.
Some expected values check internal row placement, which is more brittle
and less independent than checking only public results. The 73 portable
tests cover five origins, seven paths, eleven URLs and eleven distinct
error messages plus 39 fixed diagnostic boundaries. Repeated reasons
share one test. Fifteen additional K tests inspect private state and ABI
limits. All 145 run under native optimization, native ASan/UBSan and Pilot.
Node runs all 145 in fresh freestanding Wasm instances. An additional
smaller Wasm build checks the 73 portable cases in isolation.

The Rust harness also compares 125 complete Debug observations, including
nested values, rejection text, clone isolation, duplicate durable keys,
a failed completion, two predicate registrations after a non-admission
rule and full traces. Those comparisons run on the native adapter. Its
entire 1,983-line output must match Rust. The hand-projected differential
cases cover representative paths through the original fixtures. Some
test sequences only run in their exact original form in the integrated
suite. The 15 door tests include two tests of intentionally defective
alternatives. A passing test count alone can overstate coverage. The
negative control in [the driver](oracle/run.py) changes the live-session
guard in the linked K library and requires a typed-buffer failure and
a dependent durable-reducer failure.

[Mutations](oracle/mutations) target observable changes to identity,
gates, row publication, validation, clocks, error text and ordering.
Each edit must have one matching source site and cause a failed K test.
A compiler error cannot count as a killed mutation. The selected edits
do not establish exhaustive branch coverage. In particular there is no
proof of allocator exhaustion behavior, 32-bit arena limits, counter
exhaustion, all schema combinations, arbitrary serde implementations
or every dependent's compatibility.

A line-count check using splitlines() failed on bytes.rs with
`AssertionError: bytes.rs`. The brief counts the final empty field of
a newline split. All nine lengths agree by that convention, totaling
3,991. The audit now uses wc -l for every row and for the adapter
and harness sizes. The nine Rust files total 3,982 lines.

## Allocation, validation and ordering

K uses one owner per independently mutable component. Schema rows and
persistent UTF-8 symbols have stable indices. A zero tag retires a row. A full allocation
failure trips a checked requirement and aborts the owner. The lease
manager scans waiting proposals in admission order, allowing an unrelated
proposal past a blocked one. Tests include simultaneous wakes, expanded
reentrancy, stale release, epoch invalidation and cancellation after
grant. A separate K registry owns coordinator policies and holder pairs.
Copying these rows around an exclusive call is expensive.

The view journal records commit sequence independently of its pending
and restore flags. The snapshot test freezes after two staged writes.
The dynamic JSON validator uses an explicit stack and reverse pushes so
the first invalid member wins. On a type error the pending call survives
for a retry. A failed admission predicate consumes it and wakes waiters
without advancing the mutation epoch. The predicate bytes, typed request,
durable outcome bytes, reference counts and ordered events live in K.
The adapter supplies borrowed projections. Dynamic owner cloning copies
rows and all three payload pools for cloneable tables.

Streams allocate ring slots on demand up to capacity. The offer is
separate from the committed cursor. Suspension spends nothing. The
random stream input seed is 0x5eed. The differential uses integer payload
tokens. Rust retains generic objects and invokes callbacks. The K store
controls publication, eviction, retention and consumption. This model
cannot measure the cost of arbitrary T::clone or T::drop in K.

An individual command can still scan the live table. Sequential
iteration uses a cursor. When a call finishes, its argument and reply
trees are no longer reachable and K drops them from the active table.
The archived trace and resolved request IDs do grow with history.
Separate arenas prevent a lookup in a small live table from scanning
the trace. Permanent symbols, view journals, reserved capacity and Rust
borrow targets still contribute to memory use.

## Dependencies and local stand-ins

* Base snapshot 006 supplies text, number, JSON, codec, digest, fields,
  pull and radix. The driver checks all eight before compiling.
  The number routines format signed values, lengths and floating bounds.
  The schema lane supplies debug escaping. Local messages.lsrk supplies
  door-specific templates. The session pool in symbols.lsrk interns UTF-8.
* The unchanged grants text, SHA, codec and paths files supply path parsing,
  component coverage, UTF-8 and comparison. SHA supplies the hex alphabet
  needed by paths. scope.lsrk implements the door's private parse_origin
  grammar, including the last colon and optional plus sign. The grants
  crate's general URL normalization has different rules.
* The schema library supplies validation, resource ordering, support
  digests and evaluation, predicate evaluation and diagnostic escaping.
  The door bridge assembles trace and validation messages. The build
  compares the vendored MS_ESCAPE table with the schema lane’s Unicode
  generator on the pinned Rust compiler. No Unicode case conversion is
  used here. The owner uses only validation and comparison from base text.
* Engine API types and grants types are vendored unchanged for reference.
  Durable data uses a row with operation, attempt, recovery, failure kind
  and a blob offset. The frozen engine type contains nested ranges,
  which the scalar record import cannot carry. No shared type was forked.
* The owner build joins files because helper functions pass an
  Arena[DoorRow] and return private records. The compiler's new scalar
  record imports cannot remove this join. The schema manifest orders its
  dependency build. Imports are removed only in temporary joined output.

## Misses and authoring friction

The first lifecycle replay failed on all three builds.

```
  FAIL test_lifecycle: pilot=Ok(24) arm1=`test_lifecycle 0 24` arm2=`test_lifecycle 0 24`
```

The vector used the physical event
slot as the destruction result. K now returns the observable destroyed
bit. The subsequent refusal, event count and state check remain.
While adding diagnostic vectors, the Python driver failed with
`SyntaxError: (unicode error) 'unicodeescape' codec can't decode bytes in position 0-1: truncated \\xXX escape`.
Escaping the literal backslash fixed byte generation. A whitespace audit
reported `vendor/modules/schema/fields.lsrk:172: new blank line at EOF.`
That file is retained byte for byte from the schema lane.

[Compiler probes](BLOCKERS.md) preserve the original errors. A local
binding before a stack pop restored Lean certification. A second binding
was needed before assigning an indexed field. The owner exposes
synchronous copies, so reference-returning Rust APIs still need a cache.
Serde traits, const evaluation and generic host values remain outside K.
The session imports its four public scalar fields. The replaceable manager
now has an independent owner. The original owner Debug formatting and thread
traits have no equivalence claim. Internal arenas work on Wasm in update 4. The
native owner and schema verification retain runtime checks at residual
sites.

## Baseline

[Seven pairs](oracle/baseline.json) use a release executable, one warmup
per arm and alternating order. Each arm asks all five origins one million
times and checks two million positive results. See [the report](REPORT.md) for the medians.
The K arm pays for a generated ABI call per query. Shared-machine noise
and process-wide RSS limit precision. The separate [session workload](oracle/scaling.rs)
measures end-to-end admission and completion in release mode. It
asserts stable live lengths after each pair. The check does not measure
the allocator's high-water mark or impose a noisy time threshold.

## Native negative control

The first build of the intentionally inverted session check linked the
ordinary bindings against the altered library. The driver rejected that
run. The linker reported

```
error: linking with `cc` failed: exit status: 1
rust-lld: error: undefined symbol: laser_host__ko9_DoorStore_780af2c07a8f24f1_method7
```

The generated owner symbols differ between the two builds. Installing
each library's matching generated Rust file made the negative control
execute. The intentionally bad library produced these results.

```
test result: FAILED. 4 passed; 11 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: FAILED. 3 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The durable reducer in exact-module-doubles caught the changed guard.
The driver then restores both the library and bindings and requires
the entire positive suite to pass.

## Compiler update 2

After the coordinator merge I checked the native owner, schema join and
portable unit on 378c10b8. No live door hit appeared in SILENT-FINDINGS.
All three units resolved names. No duplicate top-level names, nonliteral
eq_at needles, f32 arithmetic, exported Arena parameters, Slice[i64] or
nonzero arena budgets appeared. The largest explicit array total in one
function was 1,920 bytes, including in the portable unit. oracle/audit.py
rechecks these constraints. The current driver gets both pins from the environment, records a
compiler binary digest and checks rustc against the reference toolchain.

The first new-toolchain integration matched 1,838 lines. The handle
reference cache now projects every field from the stable K slot. The
identity, kind, binding, owner, counts and release order are all K data.
The cache supplies only the Rust address required by a borrowed return.
A private test seeds the count at u32::MAX minus one to exercise overflow.

The view projection now reads the matched key and payload from K,
including frozen maps after a second freeze without any writes. The
new view_targets trace varies each part of the incarnation tuple and
interleaves multiple coalescing keys, Once and ReplaySafe.

Lease resume imports the public token into proposal rows. K checks its
epoch table before admission. This preserves manual changes to a token's
keys, stale status and the order of checks. The adapter only transports
the ordered key/value pairs and the coordinator registry. Both suites
passed and 1,924 lines matched at this checkpoint.

## Stream loans on the pinned compiler

A push with no supplied token now gets a slot from the K ring. The host
keeps only opaque payloads by slot. K issues an ordered batch and consumes
a delivery completion, returning the exact slots to release. Suspension
leaves them live. The host still invokes arbitrary Rust Clone, Drop and
delivery code and projects derived equality from K rows. A private test
covers boundaries in the indexed loan and release protocols. The two
rung 3 packages passed with 1,925 matching output lines. The default
40 stream mutations left only the equal-to-MAX saturation edit.

## Schema integration and grant construction

The integration at e1c90be60 supplied the missing K dependencies. I
vendored the files through support.lsrk in schema build order, the
matching typed loan adapter and updated grants and engine declarations.
The support library now checks ModuleSchema, generates digests, evaluates
declared support and computes effective resources. Every ordered row and
the lookup index live in K. This retired the local support predicate
stand-in, resource sorter and Rust validation. The adapter only projects
typed loans. An invalid schema with multiple errors checks concatenation.
The K bridge also spells each refusal in the recorded trace. A duplicate
capability and repeated path and origin grants check set and list behavior.
The public scalar fields are imported at calls that consume them.

Two development builds failed on the new compiler.

```
native K build: LSR0102 unknown K function `base_compare`
LSR0102 unknown K function `base_validate`
native K build: K line 2572: use a simple index and bind the new field value before assignment
```

The updated grants K uses base text. Both manifests now include that
unchanged file. A private test distinguishes equal and unequal UTF-8
names and invalid byte sequences. The public field sync now loads and
writes back a whole session row. The second error also stopped three
unchanged-copy mutation preflights. They were restarted with the corrected
source. No failed preflight contributes to the counts.

On Rust 1.100.1 the complete projected example matched 1,926 lines,
including 111 whole-value observations. The runtime adapter cannot
present CallOrigin::allows_interactive_auth as a Rust const fn. The
private native owner tests also cover the three copy channels and both
short and exact spelling and blob loans.

## Replaceable public lease manager

The first runtime adapter embedded the session in the manager. A caller
could replace that public field and lose pending calls, unrelated state
and schema rows. The session now borrows the seven persistent tables
from a separate owner. The adapter transports names, keys and numeric
fields. K restores edges by lease or waiter ID and removes old rows.
Temporary coordinator rows travel through their existing channel.
The regression changes public scalar fields, replaces the manager,
admits a call and takes the active manager out before querying callback
authority. Restoring the manager allows normal cancellation. This copy
protocol trades memory and time for separate ownership. The current implementation clears transferred tables before replacing
them and reclaims retired session loans after dispatch.

I stopped a check built from the earlier combined owner during its
mutation loop after finding the replacement issue. The new driver
builds the 40 directed mutations as isolated renamed call chains.
Each copied chain has a positive control before the single edit. The
original portable and owner tests still run unchanged. A compiler
diagnostic cannot substitute for a failed test.

An early focused schema mutation build omitted the record declarations
needed by the number writer. It reported

```
[LSR0101] unknown type `base_Width`
[LSR0102] unknown K function `base_Width`
```

The focused driver now joins the declarations with the transitive
functions. The full integration always uses the complete schema manifest.

## Supplemental mutation checks

The replay for each kmutate copy uses the committed vectors and targeted
private tests. An early symbol mutation changed the cursor advance to
zero on the first empty name and timed out. Moving the empty-name probe
after the nonempty probes reveals the wrong index first. The rerun
refused all 32 edits. Other gaps included duplicate admission of an
already matched capability, wrong grant kind, accepting an empty URL
authority, reading past an offered batch and conflating an absent
schema row with explicit refusal. Each now has a boundary case.

The default sample uses seed 1 and at most 40 changes per local
implementation file. The report counts a nonzero command exit as a
refusal under kmutate's rules. This may include a build rejection or
a trapped or nonadvancing program. Only the separate 40 directed tests
require a compiled test failure for each edit. The message-size survivor
was checked separately by testing that as_u32(-1) equals 4294967295
under the Pilot, optimized native build and sanitizer build.

## Compiler update 3 and expanded audit

The compiler moved to 2f0700f0 during the audit. The native, Wasm and Rust
differential and benchmark at that checkpoint used that pin. The
session and schema joins still need private arenas and records shared
by a large set of internal helpers. The new record imports do not
make an arena a transferable owner argument. The compiler rejected
the const and generic serde probes again. The Wasm arena probe still
reported `<stdin>:1325:24: error: unknown type 'LaserArena'`.
The diagnostics and source line shares are in [BLOCKERS.md](BLOCKERS.md).

Under the serialization rule the five rows that expose Rust serde
derives are partial. Earlier checkpoints counted runtime implementations
alone. The door itself consumes typed buffers and JSON values. It has no
document-format input for the adapter to parse. The original serde
traits on public types are still Rust work available to callers. The
two remaining source rows have no such derives. The negative control
in [integrate.py](oracle/integrate.py) returns zero in place of the
shared command dispatch. It must cause test failures in both packages.

[Generated inputs](oracle/generated.rs) use xorshift with seed
0x5eedcafe and the unmodified Rust SessionGrants API. The release
example tests one million paths and one million URLs, each against
the corresponding K decision. It combines schemes, authority delimiters,
hosts, numeric port edges, controls, roots, Windows drive letters,
components around the 255 UTF-16 unit limit and traversal segments.
The comparison covers an empty authority and exact tuple equality
after direct mutation of an Origin. This matters because the Rust
constructor folds ASCII case on the parsed URL only. K previously
folded both operands. Windows grants also use win:C internally
where gr_path emits C:/. The K path check now compares drive and
components separately. A million invalid UTF-8 byte sequences exercise
the three text boundaries. The diagnostic writer agrees byte for byte
with Rust Debug for every valid Unicode scalar. The generated inputs
check scope decisions. Fixed observations also check public errors.

At update 3 the mutation run covered all 16 local implementation files.
There were 595 edits,
592 refusals, no timeouts in the final samples and three equivalent
edits documented in [the survivor table](mutation-survivors.tsv).
The sample does not establish exhaustive mutation or branch coverage.


## Independent checkout audit

The driver compares new reference output with the committed fixtures
and writes only into build storage. The K-only path skips all reference
discovery. The disposable Rust integration first runs without probes.
A second pass inserts per-method scopes into the adapter copy. The
thread-local counter advances after a generated K call returns. A
method is recorded only if a return occurs during its scope. The check
discovers the expected names from the public inherent methods in the
original source and requires every name. This measures reachability.
The uninstrumented comparisons and the two negative controls check
results and whether the suites depend on the linked code.

The checked generation trace catches the Rust panic at u64::MAX and
reads the counter after unwind. A release comparison checks the wrap
and the following increment. Private tests set the handle and lease
counts just below u32::MAX. Session mismatch and edge refusal still
take precedence. Rust-to-K slice conversions are checked by the
generated bindings. Rust uses checked conversions on returned counts
and indices. Native owner loans above i32::MAX cannot cross this ABI.
The tag and field protocol uses u64 for buffer lengths and batch maxima.

The first development run mixed a previously joined store with newly
added handle and lease tests. The result was `"passed":138,"failed":2`.
Rejoining all sources passed the expanded suite. Three later lease
mutants survived until the replay checked the untouched response for
a missing holder, absence of an epoch snapshot on ordinary release
and coordinator state after suspension. The first new trace queried
the coordinator before reading the suspension result and the unchanged
copy reported `epochs trap=0 mismatch=10`. Reading the response before
the next dispatch fixed the trace. Both assertions remain.


The snapshot projection checks the number of frozen keys in K before
returning a borrowed map. Borrowed histories use the count from K and
the stream error query reads the terminal tag. The first reachability
probe omitted the extracted declarations in a disposable copy and
failed with `use of undeclared type StreamRefusal`. Running the normal
adapter installer fixed it. The probe then reached 90 methods. Direct
registry teardown was missing even though the lease teardown invoked
its K helper. A new coordinator trace destroys two distinct sessions
and repeats the first destruction to check idempotence.

Two retired-view mutations also survived. The private test now checks
that restore still includes a replayable command after retirement and
that even a stale pending bit cannot reactivate delivery to that target.

Four session edits exposed missing assertions. The private replay now
checks availability through command 86, activation with only one
condition missing, a stale parent that must publish no context or
pending call, and callback authority both with and without retention.
The precedence sequence goes from grant denial to user activation,
foreground, stale parent, then successful admission.

A trial timer using os.wait4 reported 21,504 KiB for every process.
The Python parent's pre-exec footprint inflated the Linux measurement.
The external timer reported 1,536 KiB on the same binary. The benchmark
now reads GNU time's KiB value on Linux or the maximum resident set
size in bytes from BSD time on macOS, converting to KiB.

## Independent findings and compiler update 4

The [response](AUDIT-RESPONSE.md) records each repair and its regression
check. The new Unicode pair failed on the old vendor with zero passed
and one failed test. The seeded integer comparison gave
`integer_edges trap=0 mismatch=9`. Revisiting the journal loop found
that the adapter always places a target in the first slot. A direct
journal loan tests the boundary without that prefix.

The active session table has a marker after schema construction.
Admitted trees precede their pending records. Command 130 marks each
pending root, copies its contiguous tree with one displacement, restores
the context and updates the pending pointers. Temporary object keys and
string values carry an offset above the persistent ID range. Relocation
copies the live bytes including a four-byte length. Snapshot entries can
appear on either side of their payload, so command 136 records forwarding
indices first. After a durable replacement, command 135 rewrites the
three types of binary references. Registry and lease transfer clear
their destination tables before copying live rows. K reuses released
handle slots, retaining an ordinal so release order survives. Lossless
push reads K's terminal status for both clean and error termination.

The storage tests originally failed with `test_collection_limits` because
a budget of one means one byte. A single native row needs 72 bytes
and a resolved ID needs eight. Test-only budgets now force the second
append to fail. The same test exercises insufficient packet relocation
space and detached snapshot inputs. The first scaling example failed
with `E0061: this method takes 11 arguments but 8 arguments were supplied`.
It now explicitly supplies the sync, parent and presentation arguments.
The comparison uses unique path and URL values at every admission.

The [latest mutation report](oracle/mutations-report.tsv) includes
17 tested digests, 643 seeded changes, 640 refusals and no timeouts.
Three [equivalent edits](mutation-survivors.tsv) remain. Early storage
samples motivated direct ABI checks for JSON cursor termination,
durable field preservation, nested pending calls, history allocation
and snapshot forwarding. At a cursor equal to the row count, changing
the guard from greater-or-equal to greater has no effect because the
increment now uses u64 and the loop does no work. The sampling rule
can pick different sites when the source changes.

Lean approved 1,160 of 1,865 owner sites and 1,831 of 2,712 schema
sites. The extra residual checks include indexing and arithmetic in
collection and the refreshed dependencies. These checks stay active.
No function certification failure was accepted. The owner probe builds
for Wasm again. The test module exports Boolean wrappers around the
same command traces, using a fresh instance per test and reading
linear memory again after calls that may grow it.

Of the owner residuals, 399 check bounds and 263 check arithmetic.
Thirty are in the new cursor, relocation and collection routines.
The owner and schema builds each retain the same eight rejected
call-site certificates in the published base_shortest function. The
[standalone reproduction](BLOCKERS.md) needs only vendor/base/number.lsrk
and its adjacent fields import. Both joined units report
`lean_certify_ok=true`.

## Compiler update 6 baseline

The unedited owner passed the full check, benchmark and standalone
K-only run at 335a4d45 before the ownership changes. The compiler
approved 1,162 owner sites and 1,831 schema sites with 703 and 881
residuals. All 145 cases passed in four environments, all 40 directed
mutants failed and 1,983 lines matched Rust. The 19 integrated tests
passed, and the reachability run recorded 91 methods. The first run
used an empty build cache. Each retained mutation result now records
its original compiler pin.

## Session ownership on update 6

The native owner imports DoorTrace from door_fields.lsrk. The K event
arena now stores the callback authority, the issued request number and
the diagnostic symbol needed to reconstruct history. K assigns dense
ordinals for borrowed bindings, pending calls and durable completions.
Three Rust BTreeMaps and the eager trace list are gone. The host still
keeps lazily created Rust borrow targets until mutation. State changes,
predicates and wakes read K rows independently of these projections.
The support-table builder accepts the schema library's field stream
directly and constructs the admission index and typed predicate loan
without a Rust SupportRow array. A million generated rows matched Rust's
typed loan bytes and each truncated sample was refused. The focused run
matched the 1,983 original lines and 742 new public observations. An
initial misindented durable assignment gave “expected a single indent
after a block opener” and was corrected before the comparison.

### Update 6 — lease.rs

The importer and exporter consume a fixed 12-word loan. The adapter holds
the two exclusive native sessions and copies the spellings K requests.
K orders coordinator and lease rows and resolves keys and parent IDs.
An interleaved fixture with deliberately colliding IDs checks each row
and edge. Initially the holder dispatch mutation fell through to a raw
row insert. That produced identical rows for the fixture but returned a
slot instead of zero. Checking the result now refuses all 40 mutations.
The ordinary comparison still matched 1,983 lines and 742 observations.

### Update 6 — streams.rs

Opaque T values now occupy slots chosen by K, with no BTreeMap. K supplies
logical clone and drop order after wraparound. Named operations compare
exact lossless status or the lossy ended bit. Adjacent scalar arguments
required explicit labels (LSR0108). An exported operation parameter still
fails with LSR0105 in repro/callback.lsrk. Applications supply arbitrary
capturing FnMut implementations and Rust owns T. The reference and
adapter matched 2,470 observations including clone/drop logs and large
capacities. A mutation that advanced the lossless delivery counter was
caught by adding a direct state check. All 40 faults now fail.

### Update 6 — views.rs

The custom Into<String> probe refuted the old adapter. The comparison
stopped at AssertionError with three extra “converted name” lines, one
per rejected command. K now checks admission before requesting a host
conversion. A direct test verifies the preflight leaves the clock and
journal untouched. Retire/reload read the K result rows. Discard history
and the public frozen map are only projected for borrows. Staged equality
uses K key lookup without constructing temporary Rust maps. All 2,501
observations agreed and all 40 seeded view faults were refused.

### Update 6 — handles.rs

A caller that unwinds during Into<String> exposed another mismatch. The
first successful handle was HandleId(1) instead of Rust's HandleId(2).
K now reserves the ID before conversion. The insertion still waits for
all three names. The eager record BTreeMap and release list are gone.
K exports any suffix of release order in one scan. The direct test needed
a non-reserved variable name (LSR0002 on out) and as_mut_slice rather
than as_slice for the edited output (LSR0105). Focused comparisons now
match all 2,585 lines and all 40 handle mutations were refused.

### Update 6 — individual bypass controls

The measured public-method list now drives one separate bypass per method.
Within the selected method, generated wrappers return the default scalar
without making the call. Require an actual skipped call and a panic or
different public comparison. Initially 86 of 91 were detected. Observing
is_callable and the session publication and three view methods closed all
five gaps. The focused run rejected 91 of 91 using 1,983 vector lines and
2,593 public observations. The owner sample exposed missing checks for
coordinator reset, input width and refusal details. An initial assertion
expected a count from reset but door_clear returns zero. Checking zero
and both tables directly now detects all 40 owner faults.

## Update 6 clean archive result

The three check modes passed on archive 5a115bc3b with compiler
335a4d45 and rustc 1.100.1 on Linux x86-64. The 129 archived files
retained their byte hashes and modification times. The independent
K-only run used a fresh work directory with RUST_TREE unset. The
repository check ran offline with npm update notification disabled.
It passed 22 budget tests, issue formatting and 2,169 references.

Lean approved 1,316 owner and 1,831 dependency sites, retaining checks
at 740 and 881 respectively. The same eight decimal formatter certificates
still give LEAN_CHECKER_MISMATCH in the separate base probe. The generated
tests checked one million support tables and truncated loans in addition
to the existing path, URL, invalid UTF-8 and Unicode cases. The native
comparison included 710 numeric admission observations and six schema
refusals for nonfinite bounds. It compared stored numeric bits where a
JSON number was available. Unmodified tests passed 15 plus 4. All 146
replays passed in four environments and 73 in the smaller Wasm build.

The bypass probe failed on vectors for 86 methods and on ownership for
the other five. The 40 directed mutants all failed. The edited files
contributed 319 refusals in 320 mutations, with the equivalent extent
guard recorded separately. The other eleven files retain their previous
sample and compiler pin. The combined sample is 720 of 723. This sample
counts build errors, so it does not establish semantic coverage by itself.

For 1,600 sequential call pairs the measured times were 8.375 ms Rust
and 18.944 ms K. All 2,600 pairs returned to 53 active rows, zero temporary
bytes, 461 symbol bytes and 1,311 binary bytes. Required history keeps
growing. The five-million-query benchmark medians were 6.246 ms Rust and
13.378 ms K with 1,536 KiB peak RSS in both arms. These single-machine
measurements do not cover other hosts or the native owner size limit.

## Independent audit after update 6

The reviewer found two holes in the evidence and confirmed the claimed
runtime answers. The shorter duplicate scan initially passed the same
focused replay as the original. The new Rust vectors use a four-byte
limit, with a single four or five-byte buffer and pairs of lengths
[4,1], [5,1] and [1,5]. The single five-byte case reports length.
All pairs report duplication. The truncated scan now fails with
`duplicate_over trap=0 mismatch=15`. The two distinct errors also agree
after 300 successful admissions and completions in the native comparison.

In a disposable copy I stored Rust predicates by their loan ID and called
exact_module_schema::evaluate_response_predicate in place of the K
evaluator. The new public comparison by itself still agreed. Observing
the successful schema wrapper return rejected this copy with
`('ms_evaluate_response_predicate returns', [], ['1', '0'])`. With K,
the new probe observes a pass below the threshold and a refusal at the
threshold. Flipping only the zero answer yields two successes. Flipping
only the one yields two refusals. A redundant K evaluation whose answer
is discarded would fail these checks too.

An expanded bytes mutation pass initially accepted four edits. One
adds an unread scratch slot. The others drop foreground or redirect a
diagnostic switch. A private case now tests both sides of each flag,
including stale sync, parent and presentation words.

### Validation paths from the owner

The review noted that Store::invalid walked K rows in Rust. The owner
now measures the dotted field and writes it backward into a single
loan. There is no host traversal or repeated allocation of partial
prefixes. The private K probe covers a missing field, a wrong shape,
object and array ancestry, a literal dot, an empty key, an explicit
result root and an unnamed root, plus exact and one-byte-short outputs.
The native probe reads a temporary non-ASCII field name. Rust still
converts the supplied bytes to String and projects the public error.

### Reply state and test outcomes

The full 119-edit reply pass found 18 additional survivors. A direct
test now seeds a stale wake, queries absent IDs zero and u64::MAX,
retires a cancelled row and repeats cancellation without a pending row.
It validates the result field before retrying and checks the exact
predicate request, refusal, completion and trace fields. The method
probe checks that the evaluator itself returns and that its returned
value controls the public answer.

The compiler pin changed to 3214567e during the initial merge, before
the builds and sweeps. The new test report has per-file and per-test
statuses. Both the positive replay and directed mutation check now
require a complete file, no exhausted Pilot fuel and the expected set
of test names and individual outcomes. This prevents a failed batch
from counting as a refused edit. The driver also replaces the source
path before the working path in command records, so an archive named
door-checkout-* cannot accidentally become $WORKout-*.

The first clean integration build at 3a48984a56 stopped after replay
and the 41 directed controls. Rust reported
`error[E0609]: no field 'session' on type '&store::Borrowed<T>'`.
I had inserted the new validation_path wrapper twice, once in the
unrelated borrow container. I removed that duplicate. The skipped
dispatch control then rejected the bypass in 15 original tests.

Two reply mutations initially caught by the old test then survived when
I set the diagnostic field for every value. Both changed x[2] to x[3],
substituting the result name for the reply value. The probe now sets
the name with no value for an error completion and clears the name
after the validation check for a value delivery. Both directions are
required to disambiguate these slots and test the epoch update.

### Compiler and dependency cross-check

I read the Update 7 notes after publication. The replay, positive
control and changed control each select one file. The version 2 check
rejects an incomplete entry and requires the expected tests to be
complete. Pilot exhaustion is checked separately. Nested fixed arrays
and private unsigned cases do not supply a Rust trait parameter or a
borrow that can escape an owner. The serde, generic, callback, const and
borrow probes still fail on 3214567e as recorded in BLOCKERS.md.

The eight base files match 007. The vendored grant files and shared
engine types match the merged tree. I retained the audited schema
snapshot from 549c1a092f. Twenty of its 21 K files still match the
merged schema tree. validate.lsrk has blob 3b2d428c16 at the audited
revision. Upstream now accepts another layout in the separate
ms_module_schema_validate entry and removes redundant nonempty checks
on package suffixes. Door calls ms_host_support_table_generate, which
uses ms_validate directly. The shared ms_slug_valid already refuses
empty suffixes. This lane does not call the changed entry or require
the new schema lease format. There is no local edit of the schema port.

### Mutation results after the independent audit

The final reply pass refused all 119 edits. Bytes refused 61 of 62.
Storage and owner each refused 40 of 40. These four files account for
260 of 261 under 3214567e. The extra bytes scratch word at line 28
remains unread. The 16 unaffected files retain their original per-file
records, 239 of 240 under 335a4d45 and 322 of 323 under 9d7587d8.
Together the samples refused 821 of 824 with zero timeouts. The three
remaining edits have individual explanations in mutation-survivors.tsv.
The samples count compilation and execution failures. The 41 directed
edits have a separate requirement that every changed test completes and
fails, and its original counterpart completes and passes.

### Final audit comparison

The clean archives of a974a0d403 and 31ef3b48d2 produced identical
evidence.json on Linux x86-64 with compiler 3214567e and rustc 1.100.1.
The second archive contains the additional value-versus-name checks.
The measured counts include 151 cases, 62 traces, 1,843 command steps,
2,073 vector lines, 2,593 public observations, 15 original door tests,
4 dependent tests and all 91 individual bypasses. The two predicate
answers were observed in order on all three runs. The seven benchmark
pairs and release scaling observations are stored separately. Performance
on this loaded shared machine varied across runs.

Lean approved 1,323 owner sites and 1,833 schema sites. The previous
counts were 1,316 and 1,831. The owner now includes the validation
path writer. It retains 753 runtime checks across the unit. The schema
retains 879. The origin unit has no sites. The standalone formatter still
reports eight LEAN_CHECKER_MISMATCH diagnostics with its checks retained.

Both K-only runs passed all 151 replays with RUST_TREE unset. I compared
the final owner, imported declaration, dependency, portable, stateful
and replay sources byte for byte with the full run. All matched, and
all 129 archived inputs retained their hashes and timestamps. The
offline repository gate passed 22 budget tests, issue formatting and
2,288 references across 337 LLP documents.
