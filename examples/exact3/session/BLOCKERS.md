# Session lead blockers

## Rust integration

The first adapter run hit the Linux socket path length bound. See
checks/oracle/first-run.json. Using a short private TMPDIR under the
parent of CARGO_TARGET_DIR and prebuilding exact-cli with Cargo offline
eliminated those errors. That rerun is in checks/oracle/short-path-run.json.
The Rust fixture corpus still fails without the adapter. Keep the tests,
fixture bytes, dependency versions and expected values unchanged. The
brief excludes installing the missing playwright-core module. The waits
writer identified a cached 1.65.2 copy. Subsequent scratch runs link it
when the cached manifest matches the pinned development dependency.

Archive initially inherited a second, longer temporary path from the
group runner. The stock run reported 215 session failures and 14 host
engine failures. Both included `path must be shorter than SUN_LEN`.
The group target now sits directly below the resolved Cargo root.
The original diagnostic came from close_tests.rs at 82 and the
host-engine reader_sequences_tests.rs at 29. No test was filtered.

The [18-group comparison](oracle/history/commands-merge.json) exposed
the same limit when TMPDIR contained a literal `target/..`. Resolving
the directory before creating the socket allowed all 290 library cases
to finish or report their ignored status. The linked and stock runs
still fail the same two compiled-argument cases and the Notes count.

### Session and verifier failures at the pin

The K run has exactly the same top-level failures as the control.
The case names and captured output are in checks/evidence.json.

* Five secure-journal and reader tests could not start the web host
  in the original run without the cached package. All five now pass.
* Two compiled-argument selection cases cannot select the expected
  badge or rebind the shared selection.
* The Notes driver sees four tests where its assertion expects three.
  The CLI walk cannot locate the target at app.contract line 80, the
  named-host walk fails, and four record cases stop at the whole-record
  comparison. The filtered named-host child appears in its parent's log.
* The diagnostic fixture for verify.incomplete differs, and the module
  launcher does not see module-failed within its bound.
* Two verifier CLI seeds fail on lost-clear and Notes-save expectations.
  A statics inventory omits ACCOUNT_SOURCES. A property still uses the
  retired boolean operator. A Notes guard is missing at the expected
  line and another case gets nine held and one unknown instead of
  eight held and two unknown.

### Remaining owners

The coordinator staffs the 17 open groups in GROUPS.tsv. At 9103dc16d5
archive retains public projections, file operations and buffer loans
in Rust. Waits needs the contract frontend and a dedicated
iOS simulator. The isolated carriers answer timeout on both
control and linked runs is in carriers/oracle/pipe-initial.txt. The case
passed subsequently in both complete Linux session runs. The combined library also includes selection,
history, resident, host_edits, hosting, origin, driver and inspect.
Launch has published startup, process and queue operations. The commands writer published all six coverage rows, with
partial cli.rs dispatch and three support files awaiting full replay. The launch group owns
session/src/lib.rs, including digest. The sources group still uses
ses_src_digest for that operation pending publication.
Transport still needs a live caller for the shared paged client log and
canonicalization operation. The group adapter also converts typed
engine and session API payloads in Rust. In archive the remaining
projection needs Requested and CapabilityInfo loans that outlive the
store lock. All three archive interfaces have live K callers.
Editing is complete at rung 2. The coordinator has staffed the commands group. The 18 requests
in [NEEDS.md](NEEDS.md) give the exact paths, operations and counts by
external owner. [SEAMS.tsv](SEAMS.tsv) tracks the session-owned types.
A local interface alone cannot complete a file that still calls its
Rust parser, checker, driver or application object.
Projecting typed values and publishing errors, hits and carrier counts
still involves the Rust driver and resident. The mutex and callback
live on that side. The current portable ABI cannot represent more than
u32 elements per individual tape or packet. A segmented interface
would be needed for larger documents. See research.md for details.

The source reader still uses the contract compiler for graph discovery,
parser spans and publication labels. K now parses the package manifest
and owns sorted path bytes, names and text. Rust retains I/O, public
identity assembly and compiler diagnostic conversion.
The engine owns development tables and scene objects. Two style fixtures
exercise the engine and style crates directly. They do not enter session
code. One needs a macOS retired-instructions counter and is ignored on
its target. Neither receives session replay credit.

The worker registry owns its byte keys, lexical order, wait rows, times
and verdict state in K. The Rust host retains WorkHandle metadata, verdict
objects, threads, stage files, sender order and operation projection. The
paint bridge still uses Record decoding, style validation, the Forma
index and span resolution, atomics and weak references. A single key
store or loan cannot exceed u32 bytes or elements. The lifetime of the
session must fit below the reserved u64 nanosecond deadline. The ignored
handles_ios test creates and deletes dedicated simulators. This Linux
host cannot run it. The ignored handles_web case ran separately.

The staging writer now owns its original and temporary path bytes,
preimage, replacement, lease resource names and continuation. The
host performs lease operations and supplies permissions and byte loans.
The Contract lexer, Plan instruction reader, mapped node lookup,
slot domains, test-ID disambiguation, compiler input repair, proof
requests, public candidate coordinates, overlay ordering, mapped
site exclusions, compiled literal admission, static test IDs, style
lookup and ordinary property cuts now run in K. The adapter still
relies on the Contract parser, executing a selected removal, source
span traversal, metric lookup and dynamic style writes, compilation and live source graph operations. All 30 cases in
edit_tests.rs reached K in the linked replay. The full crate and
dependent still need integration. The borrowed ABI limits a single image or
projection to u32::MAX elements. The host cannot split a larger image
across calls without retaining offsets and syntax leases across pages.

## Friction

### Combined replay with repeated private helpers

At compiler 3214567e, `laser build --static-lib` accepted the joined
module with private inlined base helpers and independent imports from
the text and radix providers. In `laser test`, ld.lld reported duplicate
laser_base_char_case, laser_base_nibble and related symbols at the
native O3 link. [The failing output](oracle/history/commands-merge.json)
lists both object files. I qualified repeated helpers and their local
calls only in the scratch replay. I would like an unexported
`fn base_nibble` to keep module scope at the native test link as well.

This three-file example produces `ld.lld: error: duplicate symbol:
laser_increment` with `$LASER test duplicate.lsrk --json`. Giving the
local function and its call a unique name passes all three arms.

In `helper.lsrk`

```text
@export_abi
pub fn increment(n: u32) -> u32:
	return n+1
```

In `reader.lsrk`

```text
from "helper.lsrk" import increment
pub fn read(n: u32) -> u32:
	return increment(n:)
```

In `duplicate.lsrk`

```text
from "reader.lsrk" import read
fn increment(n: u32) -> u32:
	return n+1
pub fn test_increment() -> bool:
	return read(n: 4)==increment(n: 4)
```

### Earlier compiler issues

* The shared registry constructor originally required generation!=0
  with generation typed u64. Importing it in a separate consumer
  produced LSR0203 on 3214567e. The constructor now requires only
  valid u32 slots. Generation is the actor's current value and a
  maximum generation refuses another make. I wanted cross-module
  requires to accept the same u64 comparison as a local body.
  In the test I chose the second byte sequence by changing a u32
  offset before taking a let slice. Rebinding the slice directly
  produced LSR1013.


* In session/src/request_json.rs the decimal scanner has three runs
  of digits and then traverses the coefficient. I wanted to keep the
  range from the first digit to the exponent across the other loops.
  The loop.lsrk reproducer fails on 2f0700f0c, 9d7587d8 and 91ed8193.

```text
pub fn scan(s: Slice[u8], pos: u32) -> u32:
	var i=pos
	let end=s.len
	while i<s.len and s[i]>=48: i+=1
	var n: u32=0
	for j in pos..<end:
		n+=i
	return n
```

Running `$LASER build loop.lsrk --lean --release --static-lib loop.a`
produces the following output.

```text
Lean certify gate failed on `loop` (3 residual site(s)): loop.scan (function 0), declared on K line 1: Lean cutpoint check failed. Function not proved. See loops on K lines 4, 6.
```

Update 6 (335a4d45) built the original reduced loop with two Lean
approvals and one residual check. On older pins, changing only
`pos..<end` to `pos..<s.len` builds. In the actual
session reader I used a digit-run helper and iterated over
`s.tail(first).take(end-first)`. I would like an unproved bound to
retain its dynamic check. The original graph reported the following
failure before that change.

```text
Lean certify gate failed on `session` (312 residual site(s)): ses_decimal (function 23) failed Lean cutpoint check, ses_read (function 26) failed Lean cutpoint check, ses_body_parse (function 32) failed Lean cutpoint check, ses_parse_expected (function 33) failed Lean cutpoint check, ses_matches_request (function 35) failed Lean cutpoint check
```

* The table-law replay for session/src/test_faults_tests.rs wanted a
  direct literal receiver. This is the shape the compiler rejected.

      pub fn prefix(n: u32) -> u32:
          let name=b"source/0/item".take(n)
          return name.len

  The diagnostic was `[LSR0107] Error line 2:2 (31..64): unsupported call target in K`.
  Binding `let raw=b"source/0/item"` and taking `raw.take(n)` works.
  Updates 5 and 6 still report LSR0107 on the direct literal.

### Module boundaries on updates 4 and 5

The earlier scalar-only assumption at the Rust boundary was too
conservative. The pinned compiler emitted Rust bindings for all 49
shared records. The record experiment in oracle/records.py uses the
generated signatures to decide which arguments to borrow.

Updates 4 and 5 accepted only flat numeric records. With
`compound.lsrk` and `testnested.lsrk` as follows, a nested descriptor
still requires either a private join or an index into a separate table.

```text
pub record Inner:
	pos: u32
pub record Outer:
	part: Inner
```

```text
from "compound.lsrk" import Outer
pub fn read(row: Outer) -> u32:
	return row.part.pos
```

Building testnested gives `compound.lsrk: K line 4: public record fields require a fixed-width integer, f32 or f64`.
The same error at line 2 occurs for this boolean in boolrow.lsrk,
imported as Ready from testbool.lsrk.

```text
pub record Ready:
	ok: bool
```

```text
from "boolrow.lsrk" import Ready
pub fn read(row: Ready) -> bool:
	return row.ok
```

On 335a4d45 testbool builds on native and wasm32. The nested case
reports LSR0203 for a missing Inner type. Changing the first line to
`from "compound.lsrk" import Inner, Outer` builds on both targets.
The frozen SesMounts and SesWaiting still use u8 flags.

### Private symbols

Leave private
parser cursors private. A private implementation helper in
internals.lsrk cannot be imported from privatecall.lsrk.

```text
fn private_helper() -> u32:
	return 5
```

```text
from "internals.lsrk" import private_helper
pub fn read() -> u32:
	return private_helper()
```

The build gives `[LSR0102] unknown K function \`private_helper\`` and
`[LSR0203] module \`internals\` does not export public symbol \`private_helper\``.
The checks formatter uses a scratch join for private syntax helpers.
The same private import still fails on update 6. Public functions
and the fixed descriptors need no such join.

### Certification through a public import

Plan's plan_utf8 calls base_validate and certifies no_alloc. The
session join with the imported validator failed on both plan_utf8
and plan_reader_str. This reproduces the failure at 9d7587d8, 91ed8193 and 335a4d45.

In provider.lsrk

```text
pub fn valid(s: Slice[u8]) -> bool:
	facets no_gc, fuel
	return s.len>0
```

In reader.lsrk

```text
from "provider.lsrk" import valid
pub fn probe(s: Slice[u8]) -> bool:
	facets no_gc, fuel
	certify no_alloc
	return valid(s)
```

`laser verify reader.lsrk --lean --json` reported
`reader.probe failed certify no_alloc`. I wanted to keep this import
and certify the transitive call. With the import removed and the
provider prepended unchanged, both ok and lean_certify_ok were true.
The real join retains the Plan claims and includes the matched base
files once. It also brings base_unit, base_emit and BASE_JSON_HEX
into scope for the observation reader.

## Update 5 build environment

During the first update 5 check, the Cargo step for ses_reference
stopped while linking zerovec-derive. The build volume had recently
reported less than 2 GiB free. The exact cause is unconfirmed.

```text
collect2: fatal error: ld terminated with signal 7 [Bus error], core dumped
error: could not compile `zerovec-derive` (lib) due to 1 previous error
RuntimeError: cargo run --offline --locked --quiet -p exact-session --example ses_reference
checks no new group evidence
```

The same complete group command succeeded through linking after
removing the failed Cargo build. It used the same joined archive.
The comparison still failed on the stock cases above. The lead now runs
the mutation cases before the Cargo comparisons to avoid overlapping
their workers.

## Update 6 stock retry

The first unmodified session test build on 335a4d45 stopped during the
build_why link. No test ran in that attempt. The linker reported
`collect2: fatal error: ld terminated with signal 7 [Bus error], core dumped`.
See [the interrupted stock run](checks/oracle/interrupted-stock.json). The shared build volume
was near capacity. The cause is unconfirmed. The full stock comparison
passed the link on retry and returned the same 11 session and six
verifier failure names as the K overlay.

## Carrier comparison on Linux

The carrier harness at 513a16a27 exports RUST_TEST_THREADS=1 to
unmodified child processes. In the stock control this prints
`... close write` after the test name. The assertion at
session/src/close_tests.rs line 211 counts zero lines instead of one.
The parent in session/tests/notebook.rs waits for a prefix on stdout
and reports `the first launch said nothing saved: Timeout` in two tests.
With only the parent flag `--test-threads=1`, both entire stock targets
passed those five cases. The three unrelated unit failures remained.
See [stock child output check](oracle/runs/stock_children.json) and
[the requested harness change](LEAD-NOTES.md).

## Provider refresh and JS carrier dependency

At 7ed7c602af the host writer changed host_design in launch.lsrk.
The first joined build stopped at the byte equality assertion in
sources/oracle/stage.py line 9. The replacement is an unchanged copy
from that merge. The prefix defining host_revision was identical.

The initial JS carrier stock and linked controls both failed 40 of
54 unfiltered cases while the default Exact tools directory lacked
esbuild. See [the first result](oracle/runs/carriers_without_ts.json).
The native Linux packages for esbuild 0.28.2 and TypeScript 7.0.2
are in the local Bun cache. The lead exposes these through scratch
links without installing packages. The stock collection launcher test
also constructs ../../runner from engine/js-carrier. That directory
and the exact-runner package are absent from this Rust pin.


## Carrier reproduction on 335a4d45

The current adapter and stock control each passed 53 of 54 unfiltered
JavaScript carrier tests. The earlier mismatch in module-only symbols
did not recur. Both still fail at hostless_ibex.rs line 1143 because
the runner directory is missing. Both Caltrain runs passed six cases
and failed the case at calls_tests.rs line 343. defaultLocation
reported no app carrier. Both hourly runs failed at calls_cli.rs line
145 with empty station-name text. The 16 session failures in each
carrier run include the five child-output failures described above.
[The fresh control](oracle/runs/stock_children.json) and
[the linked check](oracle/runs/rung3_children.json) restored those
five under the parent-only flag. The package check remains red.

### Cross-file staging and numeric rows

A production entry that imports a test-only name fails with
`LSR0202 unused import ses_path_new`. Import just the operations
the entry calls. A separate consumer can import the whole test surface.
The two-file writer now builds on both targets.

On update 6 the declaration `var rows: FixedArray[SesSourcePath,3]=fixed_new()`
in a consumer of source_path.lsrk gave `LSR1003 a local record array
needs a locally declared row`. Replacing it with an arena then using
`rows.as_mut_slice()` gives `LSR0107 unknown Arena method`.
I wanted the consumer to pass a locally allocated three-row table to a
sibling. The ABI can already lend a Slice[SesSourcePath] directly.
Update 7 resolves the fixed array limitation. A scratch consumer lent
this three-row array to ses_index_store twice. Inserting one before
two displaced the previous path to byte 3 and lookup returned rank 2.
All three native test arms and wasm32 passed on 3214567e. The full
size index still takes a caller loan.

### Archive frame size and borrowed arenas

Building a combined replay with a sibling taking
`edit files: Arena[SesSourceFile]` and `--wasm-ld-arg -zstack-size=1048576`
failed with `Wasm arena loans between modules exclude custom shims and
linker arguments`. With the default stack, Clang reported
`stack frame size (824608) exceeds limit (65536)` for the archive growth
test. I wanted to reserve the existing test stack with arena loans.
The combined check now executes the shared consumer on the default
stack and the seven groups on their test stack. The joined production
library builds on the default stack.

### Cargo scratch directory

An unfiltered link failed on laser_ses_edit_image, laser_ses_edit_writer,
laser_ses_edit_capacity and laser_ses_edit_resource. The Cargo build
script had embedded session_jobs at compile time. The K archive under
session_oracle defined all four symbols. The cached Rust library linked
the older copy. The installer now resolves CARGO_MANIFEST_DIR when the
script runs and links a library named for the digest of its contents.

The first retry still used the cached build executable. It failed with
the same four symbols plus laser_ses_sources_path_add and
laser_ses_sources_path_rank. The generated package name now includes
a digest of both the archive and the bindings. The public crate name
in adapter code remains ses_bindings. See the [linker output](checks/oracle/stale-link.json).
The next run resolved the correct library in session_oracle and linked
the six exports. Both unfiltered comparisons ran to completion with
matching stock failures. The regression test is checks/oracle/test_install.py.

### Shared consumers

A consumer of SesRefusalText also needs SesRefusal from types.lsrk,
even if it accesses the nested type only through a field. Otherwise
the compiler reports LSR0203 missing type SesRefusal. Import the
defining module in each consumer. The overlay destination name
`out` produced LSR0013 expected expression. The working parameter
is `dst` in shared/compile_request.lsrk.

### Image projection and root requests

The first interop test passed all 50 native cases but wasm32 linking
stopped before code generation. The first two builds reported
`ses_image_capture failed Lean cutpoint check` with 1,123 and 1,121
residual sites. Moving traversal of the received reports and the growing
arena to ses_image_receive fixed the gate while preserving every test.
The test owner would prefer to keep the input and result loops together.

A shared operation with `requires serial!=0` on a u64 parameter was
rejected with LSR0203. The canonical-root operation handles zero as a
terminal miss without issuing a request. A u32 contract would narrow
the ticket. A direct u64 comparison in the imported contract would
let the caller express the full nonzero ticket range.

Calling `as_mut_slice().take_mut(1)` on a fixed array of imported
SesImageChange rows failed with LSR0107. The test now lends a separate
one-element array for the short output case. A bounded subloan of the
original array would avoid that extra storage.

### Editing and mapped state

The slot domain builder initially failed the Lean cutpoint check at
ses_edit_domains. It nested a per-string range check and arena push
inside a traversal of the slot table, then traversed the arena to
publish the domain. The compiler reported
`editing.function 225 failed Lean cutpoint check`. I split value
storage and output into ses_edit_store_values and ses_edit_domain_words
using workaround 49. The native verification and static build then
passed. I would prefer to keep the value and publication loops in the
same function while retaining every capacity check.

The first combined diagnostic build reported duplicate functions
num_byte and num_char. The waits group already stages the same num
writer. Editing now checks equality before using those definitions
and retains both helpers in the standalone build.

The component target replay hit the Lean cutpoint check in
ses_edit_test_candidates on wasm32. Its counted loop read the
six-word candidates, then a while loop walked the variable-width
component replies. Moving the reply search to ses_edit_test_reply
still left the counted scan in the fixture loader. I isolated that
scan in ses_edit_test_buckets and advanced the cursor six words at a
time. Both the 562-test and 745-test wasm32 replays then passed.
I would prefer to keep the two loops beside the fixed scratch they
read while retaining all span and bucket checks.

Extending the editing build with SesRefusal exposed two cutpoint
failures in previously accepted functions. The compiler reported
`editing.function 450 failed Lean cutpoint check` for ses_edit_nodes
and 461 for ses_edit_place. Splitting each traversal into a helper
moved both errors to the helper. Iterating to a scalar row count and
using the checked copy helper for the spelling removed both failures.
I would prefer to keep the range on compiled.nodes and the candidate
record fields directly. The shared refusal writer also needs a direct
import of SesRefusal in the consumer as well as SesRefusalText.
Omitting the direct import yielded LSR0203 even when the JSON
lean_certify_ok flag was true. The check requires ok as well.


### Selected-site arena and the joined replay stack

The 16-group build succeeded on native and wasm32. The 871-edit
replay then failed at the wasm32 build with
`Wasm arena loans between modules exclude custom shims and linker arguments`.
The archive replay needs the larger stack. ses_site_capture adds
a new loan from the editing tests into selected.lsrk. The test
assembler now includes that provider beside the other arena users.
The library keeps the separate published provider. I would like
to pass the same stack size on the multi-module test graph.

### Missing graph request progress

The 1,235-vector omission check timed out after 60 seconds when
ses_edit_open was skipped. The untouched request still said start.
The adapter now checks for an unchanged operation and slot after
each successful return. A short loan can retry with the same reply.

The seed cache fixture initially reported FileNotFoundError for
oracle/restore.lsrk. The miniature tree now includes that replay file.
Fresh rejection, reuse and invalidation on every input passed.

### Provider changes at 9103dc16d5

The first join stopped at the test_steps.lsrk vendor assertion.
The lead stages the new Contract reader into its own checks copy.
The changed Forma packet and declarations require the wide error
writer. The first verification lacked forma_edit_keep and the
second lacked FORMA_EDIT_DECLARED and FORMA_EDIT_NO_DECLARATION.
The refreshed provider closure now verifies with Lean in scratch.

The first 17-group trial reported "shared type `CliRange` conflicts
with a declaration in suite.lsrk". Both consumers have identical
Contract records. The assembler now checks the bytes and keeps the
copy already in the root. The next trial reported LSR0109 on index
versus point for ses_host_argument and LSR0106 on six versus two
parameters for ses_under_root. The origin scan now uses the current
transport component reader. Hosting still needs private saved splice
metadata. The joined code reads its public checkpoint handle separately.

* The malformed publication test kept a zero-length slice of head
  across a write to head. LSR1003 correctly rejected the live shared
  loan. Taking the empty slice at each call ends the borrow before the
  next write. A prior seed also exposed a missing assertion on the
  diagnostic column. REPORT.md records the failure and the new
  independently targeted column checks.

### Driver hits and the archive replay

The 17-group library passed the production build on native64 and
wasm32. Adding the driver tests to the archive replay exposed the
same limit with ses_hit_append and ses_hit_next imported from
hits.lsrk. The compiler refused the wasm32 test build with
`Wasm arena loans between modules exclude custom shims and linker arguments`.
The replay stages the unchanged bodies locally. The library keeps the
imports. oracle/test_combined.py exercises an append and read on the
archive stack and checks that the original module remains unchanged.
A configurable wasm32 test stack with arena imports would remove
this extra assembly step.
