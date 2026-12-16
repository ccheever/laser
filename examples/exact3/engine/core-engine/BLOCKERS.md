# Core engine

## Rung 3 fails on stock Exact3 at fa6a2bcc

Run `cargo test --offline --locked -p exact-core-engine --test contract`.
Stock and the scratch adapter both report this diagnostic.

```text
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
  |
1 | exact_core_plan::Links {
  | ^^^^^^^^^^^^^^^^^^^^^^ missing `clipboard`
```

Links in engine/core-plan/src/lib.rs now has a clipboard field. The pinned
fixture in core-link lacks it. The lane cannot repair that pin. The diagnostic
run calls exact_core_link::emit in scratch and replaces only the external
fixture there. This is separate from results with the unmodified fixture.

## Missing revisions in the expanded contract build

`contracts/check.sh` first confirms the stock fixture error. Then the
scratch link generator adds only `clipboard: None,` and the portable
development run passes all 80 contract and column cases. Adding
exact_native, exact_typography, exact_canvas_images and exact_select_control
gives 69 passes and 16 failures. The same 16 names and panic occur
in the reference, observed and adapted runs. All 16 pass in portable mode.

```text
engine/core-engine/tests/contract.rs:62:52
called `Option::unwrap()` on a `None` value
```

The absent value is a revision in received. See
[the roster](contracts/oracle/native-failures.txt) and
[the comparison](contracts/evidence.json). This diagnostic cannot
establish an integrated pass.

## Native reference also fails the mirror

The combined group's stock cargo test --offline --locked -p
exact-core-engine --test oracle with exact_native and exact_typography
passed 12 tests and failed three at semantics/difftest/src/mirror.rs:176:35.
The native group recorded this independently before the lead run.

```text
insertion index (is 278848) should be <= len (is 0)
insertion index (is 3670016) should be <= len (is 0)
insertion index (is 1094713344) should be <= len (is 0)
```

The affected tests were a_direct_action_matches_lean_after_commit_and_after_refusal,
programs_match_ledger and seeded_observation. This is separate from the
default product and the contract compilation error. The fresh
3214567e native run had the same three test names and insertion
indices with stock Rust and with the adapter. The latter diagnostic
passed 279 tests and ignored two after fixture regeneration.

## Other product selections

The [data](data/BLOCKERS.md) and [drawing](drawing/research.md) runs
record two native development failures at development/tests.rs lines
84 and 137. The selected product refuses command.copyText and, for
the package case, command.writeText and modules.send. The portable
development cases pass. The data report also uses a top-level rung3
string in place of a rungs object. The group aggregator retains the
diagnostic and rejects that result.

The drawing group's Apple canvas selection passed 16 tests and
failed 24 in both stock and adapted runs. The two Canvas-specific
cases pass. Other tests expect the generic constructor or a refusal
to install a canvas. The [drawing evidence](drawing/evidence.json)
records both diagnostics.

```text
a canvas is refused and nothing is applied
create this product with its selected canvas constructor
```

## Limits on full replacement

The lead opened paint and engine for new writers with their
published interfaces. The sixteen production groups are represented
in the combined build. Geometry is complete. GROUPS.tsv records the
current lead assignment. The limitations below apply to the existing
paint and engine contributions.

* build.rs uses base_pull with serde_json's default depth limit.
  Panic payloads now match the host cases and the generated corpus.
  Source locations and the backtrace note are outside the comparison.
  The retrying adapter has removed the previous 268,435,391-byte
  input limit from the fixed allocation formula. Input must still fit
  the K slice ABI and each scratch loan must fit 4,294,967,293 elements.
  The Rust host supplies memory and debug text for failed I/O.
* border.rs needs the actual core-plan paint reader and lookup of parent
  sites and strings. K reads plan literals. The remaining lookups and writes to the Rust scene
  container remain in the adapter. The vector side constructor is not
  selected in the default Cargo product. A compiled probe exercises
  resolution, raster tint and development diagnostics.
* stacking.rs needs the same live reader. The K index borrows physical
  storage. Rust still supplies the backing Vec, Rc counter identity and
  map conversion into scene sides. At 9a723f226 core-plan provides
  cp_reader_paint for prepared K rows. The live Rust Reader hides the
  PaintRows store and its scalar operations contain function pointers.
  Supplying equivalent prepared K operations, property rows and dynamic
  stores from the session still needs an interface. The reader bridge
  continues to lend the observed paint facts. Retained slot edits and the
  actual reverse traversal have independent oracle comparisons.

* lib.rs still needs the plan admission and boot implementations, router,
  persistent session and generation, event payloads, due work, reply
  authorities, publication, scene and turn log. K chooses the order of navigation, boot, projection and refusal,
  with layout handoff before a refused projection enters the journal.
  The new K scheduler calls
  the corresponding Rust operations in the scratch overlay. BorderGrid
  carries a private resolver and the root settings store is a plan-owned
  trait object. These two setters still need typed plan support. K now decodes
  saved images and checks resource conformance. The Rust boot interface
  requires typed Value and BTreeMap materialization. Plan K owns value
  decoding and encoding. The bridge still visits sorted Rust entries
  and projects typed values into the plan's postorder transport. The
  admitted plan's name bytes and table words, and each individual
  postorder transport, must fit a u32 slice loan.
* The row-pair owner now uses the scene matcher. The Rust bridge
  still supplies host numbering and indexes. The scene packet copies
  the held rows before matching. The layout queue transfers are in K
  and still require callbacks from the open and closed sessions.
* The native-only widget method still needs the input group's displayed
  target and the plan's session layout setter. The private fixture models
  those calls and compares the intervening measurement decisions.
* lifecycle.rs schedules approved event and resize operations. K now checks posted
  viewport dimensions and font size. The bridge supplies the concrete publisher, turn
  loans, typed SessionRecord projection and reply stamps. State and viewport provide
  pieces of this path. See the input, data and publish ledgers for their
  current coverage.
* Of the five engine test rows, initial_tests.rs has separate comparisons
  for measurement and unnamed-control defaults. Its list case still
  needs projection and command publication.
  failure_tests.rs and work_tests.rs compare scenes and reader counters
  on the real session. tests/oracle.rs imports core-difftest's Lean ledger
  comparisons. Executing these with a partial bridge leaves Rust subjects.
  tests/targets.rs is ignored at the pin and requires aarch64-apple-ios.
  That target is absent from rustup target list --installed. The assignment
  forbids installing it.

These are coverage limits. The pinned fixture is the observed failure
of the integrated check. Publication, caller lifetimes and unported
test subjects need their assigned writers before crate-wide replay.

## Friction

### Shortening a record slice at 3214567e

I wanted to exercise a zero-capacity ticket grant using the same
fixed record array as the nonempty cases. With the following file,
`laser check shorten.lsrk` reports LSR0107 at line 9 for as_mut_slice
and an unsupported call target.

```text
record Item:
	key: u64

fn accept(edit rows: Slice[Item]) -> u32:
	return rows.len

pub fn shorten() -> u32:
	var rows: FixedArray[Item,2]=fixed_new()
	return accept(edit rows:rows.as_mut_slice().take_mut(0))
```

Removing just `.take_mut(0)` passes. Moving the slice operation
into the callee still produces LSR0107, unknown method take_mut
at line 8 of this file.

```text
record Item:
	key: u64

fn accept(edit rows: Slice[Item]) -> u32:
	return rows.len

pub fn shorter(edit rows: Slice[Item]) -> u32:
	return accept(edit rows:rows.take_mut(0))
```

The K sibling lends the full fixed array. The joined Rust comparison
supplies mutable slices of lengths zero through four to the same
K functions. A scalar u64 array permits the shorter loan directly,
as exercised by the header tests.

### Resolved at 2f0700f0

Every frozen record now passes into and returns from a sibling function.
Two consumers check all 323 fields in 68 records on all three arms and
Wasm. The two explicit target builds both pass. The former errors
below are historical. The compiler also fixes f32 literal intermediates.
Keep the existing typed locals and require the exhaustive colour check.

### Private dependency helpers

A joined owner still calls private functions from unchanged dependencies.
For example, native/vendor/schema/rows.lsrk defines sc_locate without
pub. A sibling test for this boundary is below. Making the provider public
would require changing a vendored file. The lead joins the provider once
and keeps sc_locate private. A package-private import would remove this
part of the join.

```text
// provider.lsrk
fn lookup(key: u32) -> u32:
	return key

// caller.lsrk
from "provider.lsrk" import lookup

@export_abi
fn test_ce_lookup() -> bool:
	return lookup(3)==3
```

Running `laser test caller.lsrk` at 2f0700f0 gives

```text
caller.lsrk: K line 5: [LSR0102] unknown K function `lookup`
caller.lsrk: K line 1: [LSR0203] module `provider` does not export public symbol `lookup`
```

### Rust bindings

The engine forbids unsafe code. Generated Rust bindings necessarily contain
unsafe calls. A scratch path dependency holds the compiler output and static
link directives, preserving the engine's prohibition. The initial Rust
probe failed with E0514. Resolve rustc from the Exact3 checkout.

### Passing stacking inputs to visit

Rust passes a whole Inputs to Stacking::visit in src/stacking.rs.
The smaller equivalent below fails at dc92ac9b. The tested implementation
uses ce_stack_pack(flags, z) with scalar fields of the shared record and
joins private helpers for the end-to-end build. An imported function
taking an imported row would preserve its type.

```text
// test.lsrk
pub record Row:
	value: u32

// add.lsrk
from "test.lsrk" import Row

pub fn get(row: Row) -> u32:
	return row.value

// use.lsrk
from "test.lsrk" import Row
from "add.lsrk" import get

@export_abi
fn test_ce_row() -> bool:
	return get(Row(value:7))==7
```

```text
$ laser test use.lsrk
use.lsrk: K line 2: [LSR0203] public symbol add.get cannot be imported into K because argument 1 is neither a scalar nor a slice
```

### Target builds and whole-record results at 378c10b8

In addition to the parameter restriction above, a reader returning an
Inputs row cannot expose a record result between files. The following
uses test.lsrk from the previous example.

```text
// make.lsrk
from "test.lsrk" import Row

pub fn make(value: u32) -> Row:
	return Row(value:)

// caller.lsrk
from "make.lsrk" import make

@export_abi
fn test_ce_make() -> bool:
	let r=make(3)
	return r.value==3
```

```text
$ laser test caller.lsrk
caller.lsrk: K line 5: [LSR0102] unknown K function `make`
caller.lsrk: K line 1: [LSR0203] public symbol make.make cannot be imported into K because its result is not scalar
```

ce_stack_read returns a packed scalar. A record result preserving
the field types would remove the encoding. On the new compiler the
earlier argument probe gives the following full diagnostic.

```text
use.lsrk: K line 6: [LSR0102] unknown K function `get`
use.lsrk: K line 2: [LSR0203] public symbol add.get cannot be imported into K because argument 1 is neither a scalar nor a slice
use.lsrk: K line 1: [LSR0202] unused import `Row` from module `test` (Go/Roc hygiene rule)
```

Even a row used only within one consumer needs the standalone join
for explicit target builds. The desired behavior is the same import
graph as the default native build.

```text
// view.lsrk
from "test.lsrk" import Row

@export_abi
fn test_ce_row() -> bool:
	let r=Row(value:7)
	return r.value==7
```

```text
$ laser build view.lsrk --lean --release --target=native64
--target requires a standalone K or Beam source file
$ laser build view.lsrk --lean --release --target=wasm32
--target requires a standalone K or Beam source file
```

### Single-precision arithmetic

The shared silent-findings audit identified the subtraction and division
in src/border.rs. The direct K expression was (v-0.33)/v. The native
intermediate can stay double. paint/inset.lsrk now binds cut as f32 and
over as f32 before dividing. Literals in the other arithmetic expressions
are typed locals too. The desired behavior is binary32 for all operations
in a typed f32 expression.


### Joined dependency and mutation anchors

At 57ddbe47c windows/join.list still refers to the removed
vendor/base/002/text.lsrk. The lead substitutes the exact text.lsrk
used by the window oracle and includes it once by content. The native
and fields lists repeat SC_SHORT and base_whitespace. The lead checks
their agreement with shared sources before omitting them. The group
decisions are in LEAD-NOTES.md.

The viewport replay originally used the K expression
`valid:width!=2143289344`, which classified only one invalid width.
It now reads all three raw words and applies the windows point predicate
and font bounds. Sharing only the point predicate by native import would
require making it public. Explicit target builds would still need a join.
Joining all of bounds.lsrk made the mutation anchor
`if not opened: return 0` ambiguous. The replay now targets the nested
branch in the revision controller.

### Returning a literal view at 9d7587d8

The usage probe varied the borrowed package name for successive rows.
Its Rust loan was a static string. The attempted equivalent was

```text
fn ce_example_name() -> Slice[u8]:
	return b"local/"

@export_abi
fn test_ce_loan() -> bool:
	var name=b""
	name=ce_example_name()
	return name.len==6
```

The actual probe reported

```text
[LSR1002] function `ce_usage_name` returns a second-class view without exactly one `project` root parameter (found 0; Law 1a)
[LSR1013] derived slice/view `name` must be a non-rebindable `let` binding (not `var`)
[LSR1013] cannot rebind slice/view `name` (prevents stack-view escape, LLP 0017.000 §1.1–1.2)
```

A function returning a view into literal storage would suffice. The
working probe calls ce_usage with the literal at each branch and
returns its scalar token. No persistent owner retains the slice.

### Sibling scratch at 335a4d45

The schema decides isolation using Slice[u32] flags and edit Slice[u8]
mask. I wanted to grow both in K, then lend their initialized slices.
This file fails under laser check with
`[LSR0107] unknown Arena method as_mut_slice`. The read-only
as_slice call also gets LSR0107. Changing u32 to u8 passes.

```text
pub fn test_lend() -> bool:
	var flags: Arena[u32]=arena_new(0)
	if not flags.push(1): return false
	let loan=flags.as_mut_slice()
	return loan[0]==1
```

The live publication now holds a K byte arena for the mask and
borrows the initialized mutable child words for flags. K saves
the original child IDs with their packed inputs in the unpublished
part of the destination. It restores the IDs as it commits the
selected prefix. The checked entry with disjoint slices remains
available to callers holding immutable child IDs.

### Sibling arena parameters and the joined ABI

Update 6 accepts an internal sibling function with an edited arena. A
flattened source that keeps `pub fn ce_ring_append(edit ring: CeInputRing,
edit rows: Arena[CeQueuedInput], item: CeQueuedInput) -> u32` tries to
export the arena. The first combined build failed with
`combined.ce_ring_append: Wasm Arena, Pool and Handle values must stay inside a call`.
Keep the function public in shared/posted.lsrk and internal in the
flattened source. The host calls ce_ring_post with numeric record rows.
The same shared record cannot back a local mutable fixed array in the
consumer. The in-process tests use a K arena and the ABI probes supply
initialized rows. No compiler change is needed for either path.

### Testing allocation refusal in shared tables

The first growth loop in the catalogue loan used the equivalent of
`while bytes.len<size` followed by `if not bytes.push(0): return false`.
A seeded deletion of that condition removed the sole side effect.
The resulting native mutant never advanced. The initial sweep was
stopped by PID and is excluded from all counts. A counted range from
the original length to size bounds the attempts even in a faulty copy.
A four-page Wasm instance exercises actual allocator refusal. I would
like a test-runner allocation limit that works identically on all arms.

### Outstanding cross-crate dependencies at 549c1a092f

See NEEDS.md for the requested interfaces and row counts. The new
registration and table handles do not construct private API stamps,
return an actual borrowed session slice, execute foreign evaluator
steps or publish the owner's style and scene tables. An imported
wire codec cannot grant any of those capabilities. The pinned fixture
and stock native mirror failures above are independent of these gaps.

### Resolved at 3214567e

The local-array restriction reported by data and routes is lifted.
oracle/records.py now passes a pair of each imported numeric record to
a sibling for editing, checks all mutated fields and checks the other
element stays empty. This also covers CeRoutesVisit and CeRouteFence.
The large URL and header byte buffers remain separate from the numeric
row descriptors. The private dependency example above still requires
the combined build.

The first canvas root mutation sweep dropped the growing push from
a while condition and its native run hit the test timeout. The root
and coverage cache reserve by counted deficit now. A bounded Wasm
memory probe checks the result when growth fails. The original sweep
was invalidated by that source change. Only the replacement sweep
counts for the changed sources.

### Web and joined owner names at 3214567e

The private snapshot owner and public projection record both used
CeProjection. Each file in isolation could name it. The joint manifest
reported both declarations. The lead now emits CeSnapshotMount for
the private session only and uses that owner for its native archive.
A module-qualified private name in a multi-owner archive would avoid
the scratch rename. The posted, projection, publisher and drawing
session ABIs remain isolated with distinct symbol prefixes.

The web entry exposes an ordered request and completion protocol.
It still needs a live core-plan session to admit and open a plan,
take work and deliver replies, the route provider to launch URLs,
the evaluator to execute code, and the style and head providers to
supply rows and apply a tree. The 2,295 consumer lines are recorded
separately. No web source row receives coverage from this publication.

## AppKit and the iOS sheet regression

With development, exact_native, exact_typography, exact_canvas_images
and exact_host_appkit, audit_p2p3_regressions.rs:925:56 unwraps an
admission error for dialog_sheet_heights_and_grabber_follow_closed_bindings.
Stock, observed and adapted runs all return Cargo exit 101 with
`implement missing format-7 constructs: {"prop.navigationDetent": 1, "prop.navigationGrabber": 1}`.
The standard native configuration passes the same iOS sheet case.
The AppKit configuration passes both additional padded list cases.

### Lean cutpoints in the scroll oracle

A refresh site comparison with a nested binding scan and emission
loop passed all 14 K tests but lost the entire function mask in Lean.
Extracting the two loops as ce_refresh_errors and ce_refresh_emits
certified both targets. A failing loop location would help distinguish
an unproved loop entry from a rejected back edge.

## Resolved fields vectors at 9103dc16d5

The updated file matches all 464 harvested rows with the same signed-zero
policy. The failure below describes the earlier aa4e82d684 snapshot.

The fields check failed in oracle/check.py at line 277 with
`AssertionError: stale vectors`. Rust emits eight additional keyframe
rows at lines 442 through 449 of verified.tsv. The extra rows are the
only difference after mixed-zero selection. A separate scratch replay
with those rows passed all 60 effects tests on three arms and Wasm.
The fields writer has the exact insertion point in LEAD-NOTES.md.

## Native location dependency at 31a620780c

The aggregate hit native/oracle/audit.py line 54 before its replay.

```text
AssertionError: (PosixPath('vendor/location/url.lsrk'), PosixPath('../../../location/url.lsrk'))
```

The upstream location provider extracted loc_lossy. Native's private
copy predates that change. LEAD-NOTES.md gives the original and new
digests and the exact refresh request. The lead retained the group
file unchanged. The diagnostic uses a different scratch tree.

## Routes and input at 31a620780c

The routes inventory reports `AssertionError: vendor/core-route/declarations.lsrk`
at oracle/providers.py:38. Updating core-route's declaration prefix in
scratch restored 44 provider matches and laser check. The group's
published copy still needs that update.

Input first failed with FileNotFoundError for evidence.json because
the lead removed a required input. After the lead fix the original
runner reports `AssertionError: stale source_sha256, regenerate with ./check.sh record`
at oracle/check.py:46. The committed receiver describes a21bfe0dd9bc.
The current production input starts with b74e5e629eb6. Both groups
have the requested changes in LEAD-NOTES.md.

## Input receiver digest resolved at 2eb275736a

The new production digest starts with b6b3b3e1 and the full replay
with ceaaa413. Both agree with the committed report. The K check
passed 195 tests and all 35 fixed controls failed as expected.
The header model matched the original million-step trace. This
resolves the prior digest failure. Native and routes still need
their group-owned vendor refreshes.

## Style provider inventory at 6af607bf61

In kernel/style, running python3 -B shared/vendor.py with an output
file followed by tree value variables theme projection stops with
AssertionError on storage. The merged storage/coverage.csv contains
only its header. Restoring the previous path list in a private copy
allowed the unmodified generator to run on current K. The bundle is
pinned and executable. The owner needs to restore that inventory
for generation directly from this revision.

The shared evaluator exports two provider tests on Wasm in addition
to the consumer test found by laser test. The runner requires all
three exports by name. A missing or failing test is an error.
