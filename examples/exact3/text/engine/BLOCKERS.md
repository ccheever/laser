# exact-text lead

## Update 7 on 3214567e

The lead owns core, shared modules and the integration checks. Flow
has a separate lane. Bidi reports three completed source files. See [the assignments](GROUPS.tsv).
A group lane can change its own coverage and evidence while working.
The lead reruns each group in scratch and records the local summary in
[the combined results](evidence.json).

* The native scanner now borrows windows with u64 positions. The
  historical single-loan limit below still applies to the original
  session. A synthetic high offset exercises the boundary. A real
  multi-gigabyte allocation has not been measured.
* K now owns page visits and work charges. The remaining work in
  src/work.rs needs the actual typed payloads from their producers.
  Rust still owns generic Vec pages, iteration, the executor,
  FragmentArena and destructors. See [the payload probe](#generic-payloads-and-drop)
  and [the owner requests](NEEDS.md). The pin still reports
  "K line 1: expected fn or pub fn" for the payload probe.
* src/lib.rs links the remaining Rust modules, their borrowed shaper
  interfaces and the no_std prelude. Removing that root depends on
  preserving those public interfaces across the remaining groups.
* tests/support/mod.rs contains fixture shapers without standalone cases.
  The fixtures run through the Rust suites. The local Unicode files are
  selected rows. EXACT_UCD_DIR is unset. The full data needed for the
  four ignored conformance cases is absent. Do not use the sample files as full data.

The four checks under [historical scope](#historical-scope-on-2f0700f0)
now give the following results.

| Probe | Current result |
|---|---|
| request.lsrk | LSR0105 requires a private function parameter and a concrete export wrapper |
| loan.lsrk | LSR1001 refuses a stored second-class view and LSR0105 rejects the expression |
| columns.lsrk | Numeric row slice accepted |
| writable.lsrk | LSR0105 expects MutSlice[u32] and finds Slice[u32] |

### Combined flow and bidi trials

The first scratch run of the merged adapter passed the normal suites but
failed its call audit with the following output.

```
RuntimeError: missing native K return: te_break_allows, te_break_push, te_lb_unpack
```

The CSS owner no longer uses those private calls. A separate token
test now compares incremental and batch results on both sides. All
139 entries returned and all 325 supplemental values matched.

The first decoration fault changed the public item projection. The
paragraph reads the descriptor directly, so the intended witness
reported the following unexpected success.

```
test an_undecorated_empty_box_does_not_split_a_shaping_run ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out
```

The revised fault check corrupts the descriptor for the shaping
witness and the public item for the nested-box test. Both witnesses
failed on the respective wrong value. The scratch rerun rejected
all 139 skipped calls and seven wrong answers.

### Mapped sources and the benchmark link

The two standalone source-coordinate tests passed. Combining the
files initially produced this diagnostic in the sibling suite.

```text
K line 14: invalid or duplicate imported name `TeItem`
```

Each test needs its own imports for an isolated run. The generator
now collects each name once per module and keeps the first-use
order. Distinct modules still have to use unambiguous names.
All 27 cases then passed on each of the four backends.

Two scratch builds of the stock Rust projection exposed missing
dependency directories and mismatched link-time optimization.

```text
error[E0463]: can't find crate for `exact_text`
error[E0463]: can't find crate for `exact_layout`
error: linking with `cc` failed: exit status: 1
ld: multiple errors: could not parse bitcode object file
```

Using Cargo's own dependency paths, thin LTO and one code generation
unit produced `"a b" 100..3` and `100..3` for the two projections.
The assertions now live in [the joint probe](oracle/call_probe.rs).

Running `./check.sh bench` at 5b3c76990b failed when compiling the
generated paragraph binding, before collecting any samples.

```text
error: could not find native static library `store`, perhaps an -L flag is missing?
error: aborting due to 1 previous error
```

The group binding names a static archive. Adding its path alone
would bundle the ordinary item allocator into the metered executable.
The [benchmark](oracle/bench.py) now chooses the C archives at the
final executable link. The production binding stays unchanged.

The first metered run also stopped on the owner participation check.

```text
assertion `left == right` failed
  left: 1
 right: 3
```

The scanner used by the timed cases borrows windows. Only the
paged Parts owner requested arena memory in those cases. The harness
now checks Parts there and drives a separate 4,096-byte owned scan
after the samples. It checks publication of 4,097 boundaries, peak
storage for the words and release to the original live byte count.
The original requirement for both owner bits remains in force.

### Repository gate on 3214567e

After adding the Unicode dispatch checks, all 22 cap tests and
the issue check passed. The reference step reached the deadline.

```text
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.

2 check(s) failed in 60.01s.
```

Standalone reference validation passed in 62.67 seconds.
The unchanged wrapper passed on retry in 55.93 seconds. It
checked 2,475 references across 337 LLP documents with zero
errors and zero unchecked references.

With the new mapped source and benchmark files staged,
`npm run check` passed in 47.73 seconds. All 22 cap tests passed.
The reference check read 337 LLP documents and 2,475 references,
with zero errors and zero unchecked links.

The wrapper passed on 0517b3b4e0 in 34.30 seconds with its original
60-second budget. All 22 cap tests passed, and the reference check
validated 2,475 references in 337 LLP documents with zero unchecked.

A later run with the query cache log changes passed budgets, 22 cap
tests and issue formatting. The wrapper reached its deadline during
reference validation. Running `python3 -B ref-check` alone passed
in 38.25 seconds with 337 documents, 2,475 references, no errors and
no unchecked references.

```
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
2 check(s) failed in 60.01s.
```

The full retry passed in 56.18 seconds with the same 60-second
limit and no changes to the checks.

#### Earlier merge run

During the merge the wrapper stopped in the cap tests. Each component
passed separately with the original thresholds. The budget checker
took 19.65 seconds, the 22 cap tests 22.69, issue formatting 0.27 and
reference validation 147.47. The reference checker covered 337 LLP
documents and 2,475 references in 74,408 files, with zero errors and
zero unchecked references.

```
caps tests: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
issues: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
4 check(s) failed in 60.14s.
```

#### Earlier checkouts

The joined build change passed all seven budget categories. The
60-second wrapper deadline expired during the cap tests. The remaining
checks inherited the expired deadline.

```text
caps tests: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
issues: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
4 check(s) failed in 60.15s.
```

Each component passed when run directly. Seven budget categories
took 41.85 seconds, 22 cap tests took 86.63 seconds and issue
formatting took 0.34 seconds. Reference validation took 159.69 seconds
for 337 LLP documents and 2,371 references across 66,365 files.
It reported zero errors and zero unchecked references.

The borrowed edge run passed budgets, all 22 cap tests and issue
formatting inside the wrapper. Reference validation exceeded the
shared limit.

```text
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
2 check(s) failed in 60.01s.
```

In the inline integration run the wrapper completed the seven budget
categories. The shared 60-second limit then expired.

```text
caps tests: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
issues: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
4 check(s) failed in 60.10s.
```

The four component commands then ran individually on aa4e82d684
plus this lane. All seven budget categories, 22 cap tests and issue
format passed. The reference check scanned 66,355 files, 337 LLP
documents and 2,371 references, with zero errors and none unchecked.

The first wrapper attempt reached reference validation after passing
budget, cap and issue checks. Its final diagnostic follows.

```text
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
2 check(s) failed in 60.02s.
```

The unmodified retry reached the same point.

```text
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
2 check(s) failed in 60.01s.
```

Running node scripts/caps.mjs, node scripts/caps.test.mjs,
node scripts/issue.mjs check and python3 ref-check individually
passed seven budget categories, 22 cap tests, issue format and
337 LLP documents with 2,305 references in 60,874 files. No
reference errors or unchecked references remained.

## Update 6 on 335a4d45

Compiler update 6 admits mutable shared records, numeric row loans,
borrowed arenas and named operations. The earlier import errors below
are historical. A stored callback that captures a host loan still needs
an explicit request protocol. See [the inventory](SEAMS.tsv) and
[requests for other owners](NEEDS.md). The end walk in paint owns the
cursor in K and consumes individual copied flow rows.

The first flattened build reported "Wasm Arena, Pool and Handle values
must stay inside a call". Keep public sibling arena operations internal
when joining. To reproduce the naming restriction, replace flow.lsrk
in the import of a scratch copy of paint/ends.lsrk with ../shared/flow.lsrk.
The compiler reports "expected a sibling .lsrk filename". Stage both
files together. A module search path for checked dependencies would
avoid copying them.

### Repository gate on the refreshed checkout

Two runs of `npm run check` exceeded the wrapper's shared deadline.
The second run ended with the following lines.

```text
Checking LLP references and metadata
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.

2 check(s) failed in 60.01s.
```

Running the same commands in sequence from the repository root without
the wrapper's deadline succeeded. `node scripts/caps.mjs` passed seven
categories, `node scripts/caps.test.mjs` passed 22 of 22 cases,
`node scripts/issue.mjs check` passed and `python3 ref-check` reported
328 LLP documents, 2,233 references in 54,233 files, zero errors and
zero unchecked references. The final unmodified
`npm run check` passed in 33.63 seconds.

## Historical scope on 2f0700f0

All nine groups have partial integration. The scans have a native loan size
limit described below. The Rust module root in src/lib.rs
still exports the typed and asynchronous APIs below. Replacing that
root requires consumers for the outstanding shaper, visitor and
queue lifetimes. tests/support/mod.rs provides two fixture shapers
and has no tests of its own. Run `./check.sh` for the production
calls through those fixtures. Run the following from this directory
to reproduce the direct translation limits on the current pin.

```sh
"$LASER" check oracle/limits/request.lsrk
"$LASER" check oracle/limits/loan.lsrk
"$LASER" check oracle/limits/columns.lsrk
"$LASER" check oracle/limits/writable.lsrk
```

The four diagnostics are LSR0005, LSR1001, LSR0102 and LSR0105.
The [bidi section](#bidi-and-css) gives the observed text. These
diagnostics rule out the direct interfaces. Explicit requests and
owned indexed buffers remain possible. The per-group sections name
what still needs that work. Current siblings accept plain record
arguments and explicit native64 and wasm32 targets. The change
probe now says "shared records require a contract-free function
with read-only inputs, plain integer records and no projections".
The result probe says "missing type `Row` required by import from
`provider`". This is a missing import in that probe. Prepend the
first line of argument.lsrk to result.lsrk in a scratch copy and
`"$LASER" check` accepts the returned Row. Changing only Slice to
SlabView in columns.lsrk also passes the native ABI build. The
resulting pointer and u32 length describe a read-only view over
matching storage. The existing Rust objects do not have that
representation. Passing all of dst to te_clear in writable.lsrk
works for this small example. It provides no subrange isolation.
Nested, float and bool fields, shared sums and the owner build
remain limited. See combined.schema in [evidence.json](evidence.json)
for current outcomes. Earlier pin diagnostics below are historical.

## Native text loan bound

The following describes the earlier TeScanOwner. The integrated
adapter switched to [bounded loans](core/windows.lsrk) on 3214567e.
The old owner still has independent admission and rollback tests.

The public scans in src/grapheme.rs and src/linebreak.rs take &str
and produce usize offsets. On a 64-bit host the integrated native
owner has a smaller domain. Reproduce with the five-line
[length probe](oracle/limits/length.lsrk) from the engine directory.

```sh
"$LASER" build oracle/limits/length.lsrk --owner LengthProbe --lean --release --emit-abi "$TMPDIR/lengths"
grep -F 'arg_text.len() >' "$TMPDIR/lengths/length.rs"
```

Both this binding and the full scan owner's begin and advance methods
contain the following guard.

```rust
if arg_text.len() > i32::MAX as usize { return Err(Error::Bounds); }
```

The Rust adapter unwraps the result. Larger loans would panic there.
The regular native function adapter also checks the u32 conversion
of the slice length. Packed opportunity history may hit row capacity
earlier than input length. No multi-gigabyte runtime result is claimed.
Both scan rows are partial. The integrated work needs a chunk protocol
with a 64-bit base offset, straddling scalar and CRLF handling, retained
lookahead and precisely the original work charges. Keep the guard.
Test the high base with small pages before allocating large real inputs.
The same issue applies to flow storage and edits.

## Friction

### Record imports on 3214567e

From [oracle/imports](oracle/imports) run `"$LASER" check FILE.lsrk`
on the named consumer. For the owner probe use
`"$LASER" build owned_result.lsrk --owner Example --lean --release --emit-abi "$TMPDIR/probe"`.
The aggregate check stages each input beside its providers in scratch.

| File | Diagnostic | Current form |
|---|---|---|
| [choice_consumer.lsrk](oracle/imports/choice_consumer.lsrk) | LSR0203 refuses the public TeChoice sum even though the producer alone checks | Keep the match beside the declaration or expose the numeric tag |
| [payload_choice.lsrk](oracle/imports/payload_choice.lsrk) | LSR0105 a K sum with payloads must be private | Join the cases with their private caller or pass a tagged record |
| [owned_result.lsrk](oracle/imports/owned_result.lsrk) | only scalars and private messages may cross a persistent owner boundary | Keep the record in the owner and lend a destination for the fields |
| [flag_slice.lsrk](oracle/imports/flag_slice.lsrk) | LSR1003 Option.present needs a fixed-width numeric type or ordinary numeric record | Use numeric flag fields for row loans |
| [row_window.lsrk](oracle/imports/row_window.lsrk) | LSR0107 unknown method tail_mut | Lend the whole array with the requested range |
| [result_missing.lsrk](oracle/imports/result_missing.lsrk) | LSR0203 missing type Row | [Import the result explicitly](oracle/imports/result.lsrk) |
| [layout_missing.lsrk](oracle/imports/layout_missing.lsrk) | LSR0203 missing type Inner | [Import both records](oracle/imports/layout.lsrk) |

The desired interface would carry the transitive result types with
the operation and allow a private owner to return one typed row.
No layout change is needed for the current frozen numeric rows.
All 78 rows and 380 fields passed in-place edits, returned values
and editable two-row loans on both targets. Each target approved
838 sites without a residual check.


### Writable subranges and constant-width fields on 3214567e

An attempted short-output test used
`edit dst: dst.as_mut_slice().take(7)` on an eight-word array.
LSR0105 reports "expected MutSlice[u64], found Slice[u64]".
The subsequent mutable loans also raised LSR1003. The test now
allocates a separate FixedArray[u64,7]. A checked writable prefix
would allow testing the exact borrowed range against a sentinel.
The proposed operation remains in [the study](research.md#sub-rfc-b-borrow-a-checked-writable-prefix).

An early ASCII word predicate without parentheses raised LSR0010
for mixed precedence classes. The working version groups the mask
before comparing it with zero. A local named out also raised LSR0002.
Use start_at for the first free output position.


### A guarded field in an imported precondition on 335a4d45

The scheduled checkpoint used a u32 step count under 256. Testing the
same field immediately before the call still produced a counterexample.
Put these two files together and run
`"$LASER" verify example.lsrk --target=native64 --lean --json`.

```text
// work.lsrk
pub record Counter:
	steps: u32

pub fn fresh() -> Counter:
	return Counter(steps: 0)

pub fn charge(edit work: Counter) -> bool:
	requires work.steps<256
	work.steps=(work.steps+1)&255
	return true

// example.lsrk
from "work.lsrk" import Counter, fresh, charge

@export_abi
fn test_counter() -> bool:
	var work: Counter=fresh()
	if work.steps>=256: return false
	return charge(edit work:)
```

The result has `counterexamples=1` and `callee_requires` with
"could not prove imported `charge` `requires:` at call site".
I would like the proof of the preceding guard to reach the sibling.
The working version in [checkpoints](shared/checkpoints.lsrk) uses the
Rust u8 field and widens only for the sum. No guard is needed for
that representation. This no longer blocks the checkpoint module.

### Importing a type mentioned only through inference

In a scratch copy of [the paint handoff test](shared/paint_state_test.lsrk),
remove TeEndCursor from the first import and leave te_end_open. Stage
paint/ends.lsrk and shared/flow.lsrk as siblings. Checking reports
LSR0203, "missing type `TeEndCursor` required by import from `ends`".
I would like the constructor result to infer the nominal type across
modules. Importing the type directly from its defining file works.

The dated diagnostics below predate update 6.

### Scope of shared declaration imports on 378c10b8

The repeatable native probe in oracle/schema.py imported 78 of 78 Te
records. The linked C program checked the sum of all 380 fields. A
three-arm test with a sibling import also passed with no target flag.
For src/work.rs, src/items.rs, src/grapheme.rs and src/linebreak.rs we
want a single schema across record calls, per-target builds and sessions.
For layout/api we also need nested metrics and tagged answers. Run the
following in [oracle/imports](oracle/imports) with outputs in scratch.
Each row names a minimal K file and the corresponding compiler output.
The check records the full diagnostic in evidence.json.

| Probe | Observed output |
|---|---|
| laser check [argument.lsrk](oracle/imports/argument.lsrk) | LSR0203 argument 1 is neither a scalar nor a slice |
| laser check [change.lsrk](oracle/imports/change.lsrk) | LSR0203 argument 1 is neither a scalar nor a slice |
| laser check [result.lsrk](oracle/imports/result.lsrk) | LSR0203 its result is not scalar |
| laser check [layout.lsrk](oracle/imports/layout.lsrk), [boolean.lsrk](oracle/imports/boolean.lsrk) or [metric.lsrk](oracle/imports/metric.lsrk) | public record fields require a fixed-width integer |
| laser check [sum_use.lsrk](oracle/imports/sum_use.lsrk) | LSR0203 module `choice` does not export public symbol `ResultTag` |
| laser build [owned.lsrk](oracle/imports/owned.lsrk) --owner Example --lean --release --emit-abi own | experimental native options require a standalone native K module with --emit-abi |
| laser build [native.lsrk](oracle/imports/native.lsrk) --lean --target=wasm32 -o module.wasm or --target=native64 --emit-abi module | --target requires a standalone K or Beam source file |

[fields.lsrk](oracle/imports/fields.lsrk) is shared by the native, owner
and [provider](oracle/imports/provider.lsrk) cases. For the unsupported
boundaries the lead assembles one declaration per name and compiles the
closed program. Native scalar calls use sibling imports directly.

A flat schema import works for 78 types. The checker rejects unused names
(LSR0202). Import exactly the records each consumer uses. A record argument
still needs a join. See the reproducer below.

```text
from "shared.lsrk" import TeWork, TeParts
pub fn te_id(w: TeWork) -> u32:
	return w.releases
```

```text
laser check unused.lsrk
check unused.lsrk (2 modules): FAILED (1.72 ms, 1 diags, 0/0 checks deleted)
unused.lsrk:   [LSR0202] Error line 1:1 (0..41): unused import `TeParts` from module `shared` (Go/Roc hygiene rule)
    hint: Remove `TeParts` from the import of shared.lsrk.
```

### Passing Work between sibling files

Rust text/engine/src/grapheme.rs::boundary_steps takes &mut Work from
work.rs. With engine/shared.lsrk as a sibling, I tried the following.

```text
// import.lsrk
from "shared.lsrk" import TeWork
pub fn te_id(w: TeWork) -> u32:
	return w.releases
// use.lsrk
from "shared.lsrk" import TeWork
from "import.lsrk" import te_id
pub fn te_get() -> u32:
	return te_id(TeWork(steps: 0, scheduled: 0, releases: 1))
```

```text
check use.lsrk (3 modules): FAILED (1.57 ms, 1 diags, 0/0 checks deleted)
use.lsrk:   [LSR0203] Error line 2:1 (33..64): public symbol import.te_id cannot be imported into K because argument 1 is neither a scalar nor a slice
    hint: Keep the call in its defining module or expose a scalar result with scalar or slice arguments.
```

I want to keep that direct call with one nominal declaration, including
an edit loan for due_chunk. I join the record-taking helpers in scratch.

### Paged archive command

The owner for work.rs Parts builds with laser build parts.lsrk --owner
TePartsOwner --paged --release --lean --emit-abi parts --static-lib
libparts.a --json. The first build selected the system ar.

```
/Applications/Xcode.app/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/bin/ar: illegal option -- D
native K build: ar failed: exit status: 1
```

This required a scratch PATH entry for llvm-ar on dc92ac9b. The owner
builds now use the system archiver directly on 378c10b8.

### Paged owner with a scalar facade

work.rs due_chunk is also needed by foreign consumers. Adding this public
function alongside an otherwise working private owner reproduces the limit.

```text
pub fn te_charge(n: u32) -> u32:
	return n

owner TeList:
	count: u32=0
	fn size() -> u32:
		facets no_gc
		return count
```

The real owner build printed `native K build: paged owners have a private ABI`
both with and without @export_abi. I keep the public scalar work call in
the native sibling graph and take only private helpers into the owner.
I would like unused non-owner exports to be excluded by the owner build.

### Arena budget discrepancy resolved on 378c10b8

The previous failure below is retained for comparison. The exact same
probe now reports 1/1 passed on the three arms. The engine still checks
its logical capacity. Both native static archives built with system ar.

text/engine/src/work.rs Parts::push and bounded gather rely on refusal
before publication. This is oracle/budget_probe.lsrk.

```text
record TeRow:
	value: u32

@export_abi
fn test_te_tiny() -> bool:
	facets no_gc
	var rows: Arena[TeRow]=arena_new(16)
	for i in 0..<4:
		if not rows.push(TeRow(value: i)): return false
	return not rows.push(TeRow(value: 99))
```

From scratch, laser test tiny.lsrk --target=native64 printed the following.

```text
  FAIL test_te_tiny: pilot=Ok(1) arm1=`test_te_tiny 0 0` arm2=`test_te_tiny 0 0`
3-arm parity test tiny.lsrk: 0/1 passed (Native -O3 == ASan/UBSan == Pilot) in 587.92 ms
```

The generated laser_rt.h initializes a 1024-byte inline buffer and checks
the budget on spill. I want the same refusal as Pilot at row five even
while inline. K checks the logical capacity before every batch, and the
paged owner uses an unbounded physical arena. A second test forces a
real spill after 256 u32 rows and checks rollback. That raw discrepancy
was present on dc92ac9b. The same probe passes on 378c10b8.

### Scoped arenas

Declaring an arena inside a vector loop with early returns gave
`[LSR1005] cannot consume outer moved value inside a loop body`.
I moved the per-case arena into a separate function. I wanted a loop
local with automatic drop on each iteration and at early exit.

```text
record TeRow:
	value: u32

@export_abi
fn test_te_scope() -> bool:
	facets no_gc
	for i in 0..<2:
		var rows: Arena[TeRow]=arena_new(0)
		if not rows.push(TeRow(value: i)): return false
	return true
```

```text
laser check scoped.lsrk
check scoped.lsrk: FAILED (0.30 ms, 1 diags, 0/0 checks deleted)
  [LSR1005] Error line 7:2 (82..97): cannot consume outer moved value inside a loop body
```

### Native pager and Unicode ROM

The line_break_class call in text/engine/src/linebreak.rs needs a
read-only trie. The first page builds rejected base_kind and then
tt_raw_line_break. This smaller module isolates the constant slice.

```text
const TABLE: Slice[u8]=b"x"

fn te_byte(s: Slice[u8]) -> u8:
	return s[0]

fn te_raw() -> u8:
	return te_byte(TABLE)

owner TeReader:
	index: u32=0
	fn lookup() -> u8:
		return te_raw()
```

```text
laser build page_rom.lsrk --owner TeReader --paged --release --lean --emit-abi page_rom
native K build: unsupported function te_raw in page trial
```

I want the same constant slice call in both owner modes. The scan
uses ordinary native Arena storage. Release reclaims the whole scan
arena at once. The independent work list stays paged.

### Syntax in owner methods

In the window code, `if histories: count*=8` gave "invalid assignment
target". I wrote `if histories: count=count*8`. `elif j.mode==4:`
gave "use an explicit return, binding or assignment". Use `else if`.
Writing `word>>28==0` gave "invalid lowered Beam [LSR0010] mixing
operator precedence classes requires explicit parentheses". I wrote
`(word>>28)==0`. A source location on the last error would help.

### Generic payloads and drop

text/engine/src/work.rs stores arbitrary Parts<T>, including items with
Rust drops and itemization tuples. I tried this minimal value type.

```text
record TePayload[T]:
	value: T

pub fn te_read[T](row: TePayload[T]) -> T:
	return row.value
```

```text
laser check generic.lsrk
generic.lsrk: K line 1: expected fn or pub fn
```

The desired operation is a typed list with its element's actual drop.
I used K row IDs for the standalone owner. A table can hold the concrete
payload once its group supplies it. The integrated adapter still keeps
Rust values, iterators, futures and their destructors. K chooses release
timing. Rust supplies the real FragmentArena and services drop. There is
no direct invocation of an arbitrary Rust destructor in K.

### Layout verification scope

The initial retirement build joined all of layout/api's core source list
using the current unit/types and unit/lib, all four graph files and then
core/retire.lsrk. The extra zero-counterexample assertion failed.

```text
laser verify retire_wide.lsrk --lean --target=native64 --json
"ok":true, "counterexamples":4, "lean_approved_sites":673,
"lean_total_sites":1127, "lean_certify_ok":true
```

Removing core/retire.lsrk reproduced four counterexamples. Removing
graph as well left three. I want a per-function list of counterexamples
in the JSON diagnostic. The engine now links only LaOptionalId and the
actual FIFO, iterator handoff and request completion declarations from
those unchanged files. This unit has zero counterexamples under the
original check on both targets. No claim is made for the wider layout
graph.

## Coordination and inputs

The lead took the unstaffed groups in dependency order. The initial
join at 95645d51d had only core and flow. Each row below describes
the original scope. See REPORT.md for the current coverage. Porting
lib.rs and the remaining typed work.rs payloads depends on replacing
the public Rust types used across these modules.

| Group | Source files | Test files | Needed before the crate join |
|---|---:|---:|---|
| flow | 2 | 1 | Items, whitespace and the payload tables |
| bidi | 3 | 0 | Base and visual resolution, resumption and CSS tailoring |
| itemize | 2 | 1 | Itemization, fallback and shaping |
| prepare | 2 | 2 | Preparation state, budgeted jobs and shared core |
| paint | 5 | 1 | Placement, alignment, painting and simple LTR |
| selection | 3 | 3 | Line selection, balance and hyphenation |
| walk | 1 | 1 | Exact and fast walk and tight widths |
| edit | 2 | 2 | Reflow state and source splicing |

The bundled Unicode tests ran. Full GraphemeBreakTest, LineBreakTest,
BidiTest and BidiCharacterTest require the external Unicode 18.0.0
files listed by text/engine/tests/ucd.sha256. Only the subsets are
available in the pin. The brief forbids downloading the full corpus.
Run `cargo test --locked --offline -p exact-text --test unicode_conformance -- --ignored`
in the stock scratch workspace with EXACT_UCD_DIR unset to see the
missing-data requirement. The delivered bidi kernels cover only
part of the public resolver. The two
host shapers in tests/support/mod.rs are fixtures without their own
test functions. Their shaping and selection consumers still use Rust.
The brief forbids independent review. Astra 6.3, Fable and Neon remain
open and there is no rung 4 claim.

## Resolved build friction

The fleet ran `./check.sh build` on aa4e82d684f and received
`usage: ./check.sh [bench]`. The new entry point in [check.sh](check.sh)
dispatches before the Rust environment checks. It calls the same
[joined build](oracle/groups.py) as the full check. The previous
join included the arena operations but left the four owner declarations
to the individual binding builds. Both targets now compile the owner
declarations with their operations. The separate native binding
checks remain in the full run.

The first Rust oracle link reported "Unknown attribute kind (105)".
Using the pin's thin LTO and one code generation unit resolved that.
The integrated harness initially reported E0463, "can't find crate for
exact_text". Passing both the native and dependency paths resolved
transitive lookup. A later benchmark got the same diagnostic with
Cargo's per-package build output paths. It now takes the paths from the
current build's compiler-artifact messages and passed all 16 workloads.
The original grapheme capacity mutation survived (2 passed, 0 failed).
Adding a distinct middle-of-chunk refusal killed it. The line-break
addition made "assert tests.count(old)==1" fail on the invalid-text
mutation. Selecting the full grapheme guard restored the intended edit.


After refreshing layout/graph the join failed with
`retire.lsrk: K line 40: expected fn or pub fn`. The selector for
la_graph_grow_queue had left its new public export annotation behind.
Selecting the entire declaration boundary fixed the join without edits
to the vendor files.

## Flow limitations

The first edge sweep reported `16 seeded, 13 refused, 0 timed out,
3 SURVIVED`. A comparison at the end of storage was masked by the
interval guard. An equality at the end of the interval was masked
by the storage guard. Treating every completed search as a continuity
query also requested a redundant successor. Added separate invalid
cursors, a check for extra successor reads, and stock insertion
positions even for a miss. The final input set refused all 16 faults
in the fast stage. No other K file was swept in this pass.

The first unchanged owner control reported `--target requires check,
verify, build or native test on a source file`. Owner builds choose
their native backend. Removing the explicit target on that path
fixed all four control builds. The shared import control also passed.

K now chooses edge ranges, opening flags, resumption and continuity.
The public vector can be replaced between calls. K borrows a row
through the adapter for every binary search step. Exposing a frozen,
typed contiguous loan would avoid this cost. The [typed payload
requests](NEEDS.md) remain open.

The first integrated retry counter assumed every build replaced
Items. The isolated itemize build uses only its own adapter. Its
observer stopped in oracle/runtime_calls.py at
`assert growth == 4, growth` with `AssertionError: 0`. I stopped that
failed parent run with exit 143 and corrected the lead probe. It
requires zero requests on the isolated path and four on the integrated
path. The isolated rerun passed.

The inline fixture first failed with `LSR0002 expected binding name`
on `out`, then `LSR0117` on a signed right shift. Naming the result
`answer` and converting the nonnegative status to u64 before shifting
fixed both. The [replay](oracle/inline.lsrk) exercises the word
boundary with a position above 4 GiB. The tested public stack uses a
u32 depth. The existing item batch, UTF-16 table and paragraph owner
still accept only u32 lengths and ranges. Full-width inputs need a
segmented owner and validated cross-segment source and style IDs.

The native item store has byte, row, open-box and UTF-16 tables plus
the real layout drain. The current typed Rust API still returns borrowed
str, slices, iterators and cloned payloads. The adapter retains those
Rust projections. K now maintains the active inline stack and matches
each closing edge by both node words. The adapter owns the initialized
backing vector and lends it for one operation. Public contiguous borrows,
typed layout payloads and retirement of the projected views still need
the [layout services](NEEDS.md) and the consuming groups. The layout publication experiment
transfers normalized bytes to the unmodified layout/api/text paragraph
implementation. The integrated result still uses Rust ShapeParagraph
and typed payloads. K selects the optional side tables and returns
their data along with the shape indices. No group requests were open at
95645d51d.

The first flow test run let the leading-only collapse mutation pass. A
supplementary-width mutation also survived when the scalar ended the
paragraph. Both now have distinguishing vectors. The combined suite
then reported `AssertionError: normal_end` after items added a second
UTF-8 check. Matching the full original guard restored the mutation.
The first items staging attempt reported `ValueError: substring not
found` on the append tail expression. The exact Rust syntax fixed it.
Additional sampled mutation survivors and their disposition are in
[research.md](research.md#mutation-sampling).


The initial owner sample let `if result<0` become `if false` after
finish. The check observed the repeated finish error but never queried
the invalid session. Read, count, project and properties now all have
to refuse after that call. The repeat sample rejected all five changes.

The first fresh-cache check after adding the seven-word projection
stopped in the mutation harness with `AssertionError: flow_publish`
and `RuntimeError: flow/check.sh exited 1`. Both read methods had the
same publication guard. Selecting by the six-word or seven-word stride
now checks each independently. The focused run refused the two changes
with 17 and 5 failing tests respectively. No assertion was relaxed.

## Bidi and CSS

The [current ledger](bidi/coverage.csv) supersedes the earlier account
below. All three rows reached rung 3. Full external conformance data
and performance parity are still outstanding.

### Before the direction and CSS owners

The original paragraph stores parallel vectors of Option levels, class,
isolate links, ranges and checkpoints. The K adapter uses word buffers
for the explicit stack, sequences and visual jobs. The first-strong
scan, isolate and run indexing, compact LTR path and Rust-owned output
vectors still require replacement. They share borrowed typed data with
the itemizer, preparation and editor. Flow projection and segmentation
also keep the host shaper. Reproduce the remaining direct API limits
with `laser check` on the following files in oracle/limits.

* [columns.lsrk](oracle/limits/columns.lsrk) gives LSR0102, "a record
  element type needs edit rows: Slice[Row] or a read-only SlabView[Row]".
  The Rust borrowed slices cannot be exposed directly as a plain shared
  record slice. Use indices or a validated view with a matching owner.
* [loan.lsrk](oracle/limits/loan.lsrk) gives LSR1001, "record
  `TeBorrowed` field `body` stores a second-class view type". A
  suspended job cannot hold a callback's borrowed UTF-8 or glyph data.
  The owner must keep the data and re-lend it on each request.
* [request.lsrk](oracle/limits/request.lsrk) gives LSR0005, "expected
  type; found `fn`". A call to a Rust shaper or an arbitrary caller
  predicate needs a request and reply interface.
* [writable.lsrk](oracle/limits/writable.lsrk) gives LSR0105, "expected
  `MutSlice[u32]`, found `Slice[u32]`". The sequence cursor accepts
  the full writable loan and a checked logical row count.

The first adapter build reported an unclosed delimiter from the match
expression, E0599 on as_mut_flattened, then E0463 for exact_text. The
stager now uses the closing brace, as_flattened_mut and both search
paths. The test-name guard subsequently caught three te_record tests
leaking from Cargo's cache. The probe build now has a separate target.

## Itemization and shaping

Run `"$LASER" check oracle/limits/request.lsrk` for the function value
error and `"$LASER" check oracle/limits/loan.lsrk` for the borrowed
field error. These affect fallback_window on dyn Shaper and the
suspended IsolatedShape request. The Rust host still owns the glyph
reply and typed ranges across waits. Reproduce the lifetime requirement
with the unchanged test an_edit_that_cannot_fit_a_scalar_keeps_the_accepted_paragraph
in itemize/check.sh. The new [Itemize owner](itemize/README.md)
holds retained glyphs and releases them on drop. K decides the
request, cancellation, fallback, cache and publication steps.
The public adapter still polls the host and converts typed loans.
The loan uses u32 offsets. The Rust surface uses usize.

## Preparation

To reproduce, run prepare/check.sh and inspect the synchronous and
pre-poll cases in lines/scheduling_tests.rs. The latter drops a pinned
future with 8,192 or 65,536 marks and must observe 33 or 257 deferred
release steps before any computation starts. Rust retains this drop,
the shared PreparedCore, visit order, rare columns, style and shaper
loans. The request and loan reproducers in oracle/limits show why the
current ABI cannot store those borrowed callbacks on a K task. A
request queue and shared payload owner must cross every consumer before
removing the typed Rust future. Rerun the standalone retirement probe
to distinguish the working K page cursor from the missing drop.

## Paint

Run paint/check.sh for the line-width, piece and walk checks. The
original fast.rs glyph loop borrows a subrange of records. Compile
oracle/limits/columns.lsrk to reproduce LSR0102 on a read-only record
slice. The projection used by the K logical pen allocates where the
Rust fast path borrows. Alignment attachments, piece and descendant
maps, shape replies and emission still share a Rust-owned PreparedRef
across yields. oracle/limits/loan.lsrk and request.lsrk reproduce
the stored-view and callback failures for that path. The pinned
tests in paint/ends.rs seed a whole walk between yields. The new
adapter preserves that switch so the cost test still detects the
change. No result covers direct K publication of a typed Line.

## Selection and current pin

Run `"$LASER" verify vendor/base/007/libm/remainder.lsrk --target=native64 --lean --json`.
The private unconstrained base_m_mod has one counterexample. Remainder
uses two integer remainder operations, and the verifier cannot infer
the divisor contract of the callers. See research.md for the joined
precondition and the two differential runs.

The selector in lines/balance.rs is a function pointer returning a
boxed BalanceSearch. Its poll takes a mutable closure that may
suspend a measurement. The callback in oracle/limits/request.lsrk
is a minimal failing type. The same limit affects the exclusion-band
provider. oracle/limits/loan.lsrk covers the outstanding measurement
over a borrowed PreparedRef. End-to-end Rust tests keep these host
traits. Style admission and exclusion intervals are still Rust.
Use `selection/check.sh` to reproduce the substituted widths and
the unchanged assertion on invalid balanced ends.

On compiler 2f0700f0 the earlier argument and explicit target limits
are historical. Run the probes in oracle/schema.py to check the
remaining import forms. Neither partial group claims independent
ownership of the paragraph's borrowed data.

## Walking

Run walk/check.sh to compare the tight-width requests and the estimated
and exact walkers. A measurement that needs a shaper returns an explicit
refusal to K. The borrowed shaper, run lookup, line visitor and paint
retry still operate in Rust. The visitor is an arbitrary FnMut. Run
the request and loan cases in oracle/limits to reproduce the callback
and retained-borrow errors. These block replacing the public Rust
walker directly. The numeric solver itself runs without storing any
visitor or viewing a Rust object.

## Editing

The styled source retains a UTF-8 String, typed inline markers and
shared Rc<Prepared> lines. Run edit/check.sh for the generated box
edits, streaming replacements and failure vectors. Compile
oracle/limits/loan.lsrk to reproduce the error from retaining a
borrowed source in a pending job. oracle/limits/request.lsrk reproduces
the missing callback type used by apply_in_environment for exclusions,
balancing and face selection. Rust still owns restart checkpoints,
joined suffix publication, reclamation and staged rollback on a host
failure. The K splice has distinct input and output buffers, so a
refusal leaves the input intact. A single ABI slice has u32 length.
Very large source or marker arrays beyond that ABI range are outside
the comparison. The tests cover checked 64-bit offset arithmetic.

The first replay declared a local named out and got LSR0002. It now
uses dest. The first splice loop had a nested for with several
continue paths. Lean refused its cutpoint and callers. Splitting
the per-piece choice into te_piece_part fixed verification. I would
like the diagnostic to name the failing loop edge and its obligations.
The first edit run also reported six failing batches. Native trace
comparison isolated 100 wrong expectations for window growth in the
replay. It now first requests the initial three lines of lookahead.

## Lead branch verification at f76ba96023

The guarded build passed in 21.15 seconds and reproduced the clean
clone results. The final report-only change had three wrapper runs
reach the reference deadline. The cap and issue checks passed.
Standalone reference validation passed in 53.69 seconds with 2,475
references and zero errors or unchecked references.

```text
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.

2 check(s) failed in 60.00s.
```

```text
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.

2 check(s) failed in 60.01s.
```

The third run repeated the 60.01-second result above.

## Joined build at 2eb275736a

A clean integration clone reached the independent source inventory in
0.34 seconds and stopped with this diagnostic.

```text
ValueError: production sources missing from joined program: ['itemize/buffer.lsrk']
```

The [join](oracle/groups.py) now registers TeItemizeBuffer. The native
and wasm32 builds with Lean passed in 16.35 seconds on the lane and
17.46 seconds in the clean clone after applying 64126cc3b3. The source,
native object and Wasm bytes matched. The guard allowed only verify
and build for the joined program and denied Cargo and rustc.

## Repository check after the glyph owner merge

At 1074c4c89b the seven budget categories, 22 cap tests and issue
format passed. The wrapper ended with this output.

```text
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.

2 check(s) failed in 60.01s.
```

The same reference check run separately took 82.72 seconds.

```text
ref-check: ok — 337 LLP docs, 2549 refs in 82983 files, 0 errors, 0 unchecked
```

## Integration at 6af607bf61

The clean clone at 6af607bf61 still failed after 0.58 seconds.

```text
ValueError: production sources missing from joined program: ['itemize/buffer.lsrk']
```

That merge changed no engine files. The clone fast-forwarded to the
lead merge db5f8a5bdb built both targets with Lean in 19.76 seconds.
All three artifacts matched the earlier guarded build. The joined
check on the lane matched them too.

The first full run with the seventh owner passed all eight group
checks and 99 Rust tests per implementation. After 1,078.58 seconds
it stopped at the return audit.

```text
RuntimeError: missing native K return: te_parts_index, te_parts_last_index
```

The original suites no longer called both indexing methods after
the Itemize changes. The [page test](oracle/call_probe.rs) checks
an empty list, edits the final and preceding pages, empties the tail
and then pops from the earlier page. A direct rerun on the stock and
linked workspaces observed all 162 required entries, preserved all
325 compared values and passed both additional Itemize tests.

## Cancellation in Drop

The separate negative run first reported this output.

```text
te_itemize_cancel 0
test itemize::fallback_tests::a_one_byte_fallback_window_accepts_ascii ... ok
RuntimeError: undetected early return at te_itemize_cancel in itemize::fallback_tests::a_one_byte_fallback_window_accepts_ascii
```

The two [session](itemize/oracle/adapter/runs.rs) and
[shape](itemize/oracle/adapter/isolated.rs) destructors intentionally
ignore the cancellation result. Neither may panic during unwinding.
The negative harness now verifies the skip marker and normal return
from the corresponding Rust case. Independently, [two state tests](oracle/cancel_probe.rs)
require a stage change, cleared output and rejection of a second
cancellation without further changes. Both tests passed with the
native bindings and failed individually on a skipped call. These
state tests are separate from the unmodified Rust suites.
