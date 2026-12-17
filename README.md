<a id="fire"></a>

# Laser K

[confirmed] Charlie Cheever selected **Laser K** for new development on
2026-12-14. Write K in `.lsrk` files. The compiler also accepts Beam
in `.lsr` files. Start with [K syntax](#experimental-k-input) and the
[porting study](llp/0041-before-parallel-ports.research.md).
The [Exact3 framework](examples/exact3/README.md) and
[game](examples/game/README.md) examples are experimental overlays.
Rust remains in production.

[The design goal](llp/0000.000-fire-goals.principles.md#what-an-exact-request-means)
is to keep ordinary K readable while giving experts control over
storage, registers and the exact instructions in a hot routine.
[Try the experiments](examples/direct/README.md) for layout checks,
aligned scratch and Arm64 instructions. [LLP 0046](llp/0046-direct-control.research.md)
explains the guarantees and the open work.

Use fixed widths for portable data. A standalone module can opt into
`usize` when the computation depends on pointer width. Pass
`--target=native64` on a 64-bit host or `--target=wasm32` for WebAssembly.
Check each target you intend to use. See [both count examples](examples/counts/README.md)
for conversions and [RFC 0041.004](llp/0041.004-target-sized-integers.rfc.md)
for the experimental limits.

Laser takes its name from both the focused beam of light and the sailing
dinghy. The tools use sailing vocabulary (`laser`, **Pilot**, **Sunfish**,
**Chandler**). The [naming decision](llp/0000.001-language-name.decision.md)
records the rename from Fire and the tool names.

## Background and design goals

On 2026-12-11 Laser v2 restarted from scratch. Laser v0 was archived at
git tag `archive/v0-2026-12-11` and cleared from the working tree (its LLPs stay
in `llp/` as historical evidence). Laser v2 is specified in
[LLP 0011](llp/0011-laser-v2-ibex3-systems-partner.rfc.md) after a two-pass
blind multi-family panel review.

These are design goals. See the linked studies for measured results.

Laser v2 is an **agent-native, cheaply verifiable systems language built to pair
with `ibex3`** — replacing Rust as the native lower half of our stack (`exact3`,
`snapback6`, `ibex3` itself, and `Exposé`), while `ibex3` owns dynamic
TypeScript/JavaScript, GC application logic, npm packages, and OTA modules:

- **High runtime performance with verified safety:** Tier-1 FDAVS kernels beat
  idiomatic Rust via DBM/Farkas proof-deleted bounds and overflow checks, sound
  `restrict` non-aliasing, SIMD, and SoA/slab layouts; Tier-2 systems code
  targets Rust parity with lexical field-path exclusivity and generational
  pools.
- **Zero-glue `ibex3` data sharing & VM hosting:** Native `SharedBytes`,
  `TypedSlab` (`IBSL v1`), linear `FrameBuffer`, linear `HostArenaLease`,
  `no_gc`-scoped `Ptr32<T, Cage>`, and LLVM-IR-verified `tailcall` /
  `preserve_none` dispatch.
- **Fast compilation & tiny disk footprint:** No lifetime solver, no
  proc-macros, acyclic modules, two-regime generics (monomorphized Tier-1,
  layout-passed Tier-2), and a single machine-wide bounded-LRU content-addressed
  **Sunfish** cache across all git worktrees.
- **Cheap, boundary-honest formal verification:** Built-in Tier-1 relational
  abstract interpretation (`< 20 ms`), Pilot checked oracle, modular SMT,
  executable lockstep seam models, and hash-bound Lean 4 witness replay.
- **Designed for agents to write:** Strict local reasoning boundaries,
  compiler-as-an-oracle JSON queries, `--spec-lock`, and unified non-blocking
  deterministic simulation testing (DST). Humans review specs, contracts,
  capability/TCB manifests, tests, and audit reports.

## Planned toolchain

| Name | Role |
|---|---|
| `laser` / `laserc` | Compiler, CLI, structured `--json` diagnostics, semantic queries, `--spec-lock`, and `laser audit` |
| **Pilot** | Checked reference interpreter and PBT falsification oracle |
| **Sunfish** | Machine-wide deduplicated, bounded-LRU content-addressed build and proof cache |
| **Chandler** | Future discovery, docs, and audits |

<a id="experimental-k-input"></a>

## Writing K

[confirmed] Charlie Cheever, 2026-12-14. **Laser K should be faster
to author and faster to compile than Rust.** These are first-class
[language objectives](llp/0000.000-fire-goals.principles.md#laser-k-objectives)
alongside runtime performance and verifiability. Measure time to
a correct change and time to a runnable build separately. Both
comparisons are open.

[confirmed] Charlie Cheever, 2026-12-14. K should compile quickly and
produce efficient code by default. Prioritize [author control over hot
code](llp/0000.000-fire-goals.principles.md#performance-priorities-for-k).
The [worked example](llp/0034.013-specification-driven-optimization.research.md#tuning-one-function)
shows how to keep a portable reference while tuning one function and
where verification ends today.

[confirmed] Charlie Cheever, 2026-12-12. K should be a complete systems
language for Exact3 itself, its applications and other systems. Either K or
TypeScript can be the starting point. A TypeScript application should import
K functions and types directly. A K application should add TypeScript via
Ibex3 with one import. Generate the bindings both ways, share large buffers
with clear ownership and no copies, and make it practical to move a hot
function across the boundary. Keep GC off the hot path and omit Ibex3 from
K-only builds. These are design goals. The [experimental bridge](#typescript-and-k)
implements a small synchronous subset for closed K modules.

[observed] This branch accepts `.lsrk` files through the
[compact reader](crates/laser-syntax/src/compact/mod.rs). It translates into
the existing Beam grammar before elaboration. Ordinary `.lsr` files keep
their parser and formatter. Try the [Notes controller](examples/notes.lsrk)
after building the release CLI.

```sh
target/release/laser check examples/notes.lsrk
target/release/laser fmt examples/notes.lsrk --stdout
target/release/laser fmt examples/notes.lsrk --spaces --stdout
target/release/laser fmt examples/notes.lsrk --readable --stdout
target/release/laser lower-k examples/notes.lsrk
```

[observed] A [native K project](llp/0034.004-k-frontend-and-incrementality.rfc.md#native-k-modules)
can import functions from sibling files. The [line counter](examples/native_lines/app.lsrk)
uses two public functions from [lines.lsrk](examples/native_lines/lines.lsrk).

```text
from "lines.lsrk" import breaks, trailing

pub fn main(data: Slice[u8]) -> u32:
	facets no_gc, fuel
	certify no_alloc
	return breaks(data:)+trailing(data:)
```

```sh
laser=target/release/laser
"$laser" check examples/native_lines/app.lsrk --entry main
printf 'one\ntwo' | "$laser" run examples/native_lines/app.lsrk
"$laser" build examples/native_lines/app.lsrk --exe count-lines
"$laser" build examples/native_lines --k-modules --static-lib lines.a --json
```

[observed] The command prints `2`. The native entry uses the same CLI argument
types as a single-file program. Use a fresh path for `--exe`. A named file
selects its reachable K modules. A directory selects Beam roots by default.
Use `--k-modules` on `check` or `build` for all K roots in a directory.
Directory JSON lists selected and omitted files. Put imports before declarations.
Use simple module identifiers and unique exported function names across the
graph. Imported functions must be `pub`. Scalar results with scalar and
slice parameters are supported. Shared record signatures have the extra
restrictions below. The launcher requires Lean and retains runtime
checks. It needs neither a TypeScript toolchain nor Ibex. Use separate closed
K modules for script imports.

[observed] Native K files can [share Copy records](llp/0043.017-record-graphs.rfc.md#nominal-closure).
Put the declaration in a sibling file, even one with no functions.

```text
// fields.lsrk
pub record Pair:
	left: u32
	right: u32
```

```text
// app.lsrk
from "fields.lsrk" import Pair

pub fn value() -> u32:
	let p=Pair(left: 1, right: 2)
	return p.left
```

Running `laser run app.lsrk --entry value` prints `1`.
Fields may be `u8`, `u32`, `u64`, `i32`, `i64`, `f32`, `f64`, `bool` or other
public records. Keep a single defining module for each type. Import each
type directly from its defining module, including all nested types.
For example, add two more siblings next to `fields.lsrk`.

```text
// selection.lsrk
from "fields.lsrk" import Pair

pub record Selection:
	span: Pair
	active: bool

pub fn choose(s: Selection) -> u32:
	if s.active: return s.span.right
	return s.span.left
```

```text
// selected.lsrk
from "selection.lsrk" import Selection, choose
from "fields.lsrk" import Pair

pub fn test_choice() -> bool:
	let p=Pair(left: 1, right: 2)
	return choose(Selection(span: p, active: true))==2
```

Run `laser test selected.lsrk`. To include another file's tests,
name both files, for example `laser test selected.lsrk geometry.lsrk --json`.
Each file runs its own `test_` functions, including private ones. An import
makes a function callable. Only an explicit file argument selects its tests.
A test takes no arguments and passes by returning true or an integer zero.
Rename parameterized helpers that start with `test_`. A file with no tests
now fails, and a failing entry does not stop the remaining files.

In [test report version 2](llp/0043.026.000-test-selection.rfc.md#final-contract),
check `ok` and the process exit status. The `entries` list gives each path,
the tests found and their outcomes. A missing file or an incomplete
native run can leave `failed` at zero with `entry_errors` positive.
Pilot gets five million steps per test by default. The native executable
for each file and optimization mode has a five-minute limit.
Use `--pilot-fuel 8000000` or `--native-timeout-ms 600000` to raise them.

In a [fully labelled Copy record](llp/0043.027.001-constructor-labels.rfc.md#source-evaluation),
`Pair(right: 2, left: 1)` sets the same fields as `Pair(left: 1, right: 2)`.
K evaluates each expression once, from left to right as written.
An edit in the second expression cannot change the value captured by the
first. Use declaration order when transferring ownership.

A [named scalar slice](llp/0043.027.000-view-lifetimes.rfc.md#lifetimes)
can finish borrowing before the end of its block. For example, the write
below is legal after the last use of `head`.

```text
fn mark_first(edit buf: Slice[u8]) -> u32:
  requires buf.len>0
  let head=buf.take(1)
  let n=head.len
  buf[0]=1
  return n
```

A copy or a view derived from `head` keeps the borrow alive through
its own last use. In the declaring block an entire call, branch or loop
counts as one statement. A use inside a loop keeps the borrow through
the whole loop. Keep explicit parentheses when comparing a shifted
value, as in `(x>>2)==y`.

To [lend both halves](llp/0049.001-split-loans.rfc.md#proposal)
of the same scalar slice, use the same immutable index twice.
For example, the [swap program](examples/starts/partition.lsrk) calls
its helper like this.

```text
if k>data.len: return 2
return swap(edit left:data.take_mut(k),edit right:data.tail_mut(k))
```

Either half can be empty. For read access use `take` or `tail`.
K accepts a common literal or the same immutable u8 or u32 binding.
Capture a computed cut once with `let`. The original slice stays
borrowed through the last use of both halves and their descendants.

Ordinary K files can also share
[functions that edit their arguments](llp/0043.019-cross-file-edits.rfc.md#edited-arguments).
For example, add this function to selection.lsrk.

```text
pub fn mark(edit s: Selection, edit dst: Slice[u32]) -> bool:
	requires dst.len>0
	dst[0]=s.span.right
	s.active=true
	return true
```

Add `mark` to the import from selection.lsrk. With a mutable
`Selection` named `s` and a mutable fixed array named `buffer`, call
`mark(edit s:, edit dst: buffer.as_mut_slice())`. A false return can still
leave edits in place. A failed precondition stops the call before edits.

These cross-file signatures can borrow an arena of scalar or shared
Copy values, take scalar slices and return a scalar or shared Copy value.
Use `requires` with u32 or bool parameters, fields, lengths, comparisons,
logic and checked u32 addition, subtraction or multiplication.
Keep postconditions, projected parameters and transfers of ownership
outside this subset. Use private records for checked constructors.
Foreign callers must supply valid, initialized fields, including
[boolean values](llp/0043.018-boolean-fields.rfc.md#revised-foreign-contract).

A sibling can [borrow rows](llp/0043.025.003-row-calls.rfc.md#across-a-call)
of a shared record when every field, including each nested field, is a
fixed-width number. For example, add two files beside `fields.lsrk`.

```text
// pairs.lsrk
from "fields.lsrk" import Pair

pub fn swap_first(src: Slice[Pair], edit dst: Slice[Pair]) -> bool:
	if src.len==0 or dst.len==0: return false
	let p=src[0]
	dst[0]=Pair(left: p.right, right: p.left)
	return true
```

```text
// client.lsrk
from "fields.lsrk" import Pair
from "pairs.lsrk" import swap_first

pub fn copy_pair(src: Slice[Pair], edit dst: Slice[Pair]) -> bool:
	return swap_first(src:, edit dst:)
```

Run `laser check client.lsrk`. The caller supplies separate initialized
arrays. A successful call replaces only the first destination pair.
`Selection` above contains a Boolean, so pass it individually. Local
fixed arrays of records still require a flat, locally declared row.

[Borrowed arenas](llp/0043.021-borrowed-arenas.rfc.md#internal-calls-and-host-names)
stay within a Wasm invocation. Create the arena in the root or a private
helper. A sibling can take `edit gaps: Arena[u32]` and update the
caller's storage. Such functions are internal to the linked module.
Graphs using these loans exclude custom C shims and linker arguments.
Explicit exports must be host-callable functions.

[observed] For large native projects, try [batched proof replay](llp/0034.004-k-frontend-and-incrementality.rfc.md#parallel-source-processing).
`--batch-lean` allows up to eight simultaneous Lean processes.
`--batch-lean=N` sets a limit of 1–24, capped by the available CPUs.
Higher limits can reduce latency and increase memory use. The limit applies
only to replay. K source processing and module compilation each use at most
eight workers. The native launcher can compile on one additional worker.
Every selected module still goes through fresh proof checking before linking.

```sh
"$laser" build examples/native_lines/app.lsrk --batch-lean=4 --exe batched-lines
printf 'one\ntwo' | "$laser" run examples/native_lines/app.lsrk --batch-lean
```

[observed] The formatter defaults to one tab per level. `--spaces` keeps tight
operators with two spaces per level. `--readable` also spaces the operators.
Indent the entire file consistently. An inline statement ends its block on
that line. The first executable statement ends the function contract.
A blank line has no effect. Each parameter that allows mutation needs its
own `edit` marker, even inside a group of names with a shared type.

[observed] When the local and the label have the same name, write
`add(edit total:, left:, right:)` for
`add(edit total: total, left: left, right: right)`. Record constructors
also accept this shorthand. Argument order still matters. Direct calls to local and imported functions require `edit` for mutable
parameters in either spelling. Owner methods can group parameters such as `tag, id: u32`.

```text
fn clear(edit rows: Slice[u32], lo, hi: u32) -> bool:
  facets fuel, no_gc
  if lo>hi or hi>rows.len: return false
  rows.fill(lo,hi,0)
  return true
```

[observed] The prototype supports single-line signatures, named calls,
scalar locals, indexing, guards, `while`, `for i in lo..<hi:`, and operations
on a named slice. Both ranges and `fill` exclude the upper endpoint.
`s.copy(dst,src,count)` handles overlap. `s.swap(i,j)` exchanges two
elements. Use valid ranges. These expand to ordinary Beam reads and writes
with their usual checks. A failed check does not roll back preceding writes.
See the [execution tests](crates/laser-cli/src/compact_tests.rs).

[observed] Slice lengths are `u32` on native and Wasm. For a `u64`
index, check the full value against the widened length before converting.
The same rule applies to `bytes.tail(as_u32(n))`, where an empty tail
at `n == bytes.len` is valid. A guard alone does not change the type.
A single byte slice cannot describe 4 GiB.

```text
fn lookup(bytes: Slice[u8], index: u64) -> u8:
  if index>=as_u64(bytes.len): return 0
  return bytes[as_u32(index)]
```

[observed] A private K function can take one
[named operation](llp/0043.025.006-named-operations.rfc.md#static-selection).
The caller selects an ordinary function in the same module. For example,
the loop below can stop as soon as its predicate accepts an ID.

```text
fn contains(ids: Slice[u32], accept: fn(u32) -> bool) -> bool:
  facets fuel
  for i in 0..<ids.len:
    if accept(ids[i]): return true
  return false

fn is_even(n: u32) -> bool:
  return (n&1)==0

pub fn has_even(ids: Slice[u32]) -> bool:
  facets fuel
  return contains(ids, is_even)
```

[observed] The compiler checks one body per selected target. Supply a
concrete caller. Use a public wrapper like `has_even` for other modules.
Operation inputs can be fixed-width scalars, scalar slices or nonempty
Copy records built from fixed-width scalars and other such records.
Pass a record by value. Return a fixed-width scalar. Anonymous inputs take positional arguments. To edit a slice, or
when ordinary calls require names, name every input and match the target's
labels. For `op: fn(i: u32, edit log: Slice[u32]) -> bool`, call
`op(i:, edit log:)`. Keep each edit visible through the enclosing call too.
See the [visitor tests](crates/laser-cli/tests/outcomes/operations.rs).

[observed] You can [forward the operation](llp/0043.028.000-forwarding-operations.rfc.md#forwarding)
to another private helper. For example, given the predicate `test` of type
`fn(u32) -> bool`, call `contains(ids, test)`. Match the input labels,
types, modes and result exactly. An operation cannot capture, escape, be
stored or participate in recursion.

[observed] Run `laser verify file.lsrk --lean --json` to see `lean_functions`.
Each row counts static check sites in one concrete function in the root
module. Use `template` and `target` to compare specializations across builds.
Site approvals alone do not establish a function's postconditions.

[observed] A local K helper can come after its caller. Lean checks
acyclic dependencies first, so a proved result can justify the next
operation in the caller. The rows above stay in module order. A call
inside a mutual cycle may still need a runtime check. Direct recursion
fails Lean verification. See [proof order](llp/0043.029-proof-order.research.md).

[observed] In the [fixed queue](examples/fixed_queue.lsrk), the caller
provides an initialized writable u32 slice. A fixed arena starts empty.
A full push returns false and leaves every element and the count intact.
Clear resets the live prefix and preserves backing bytes. A read outside
that prefix traps. One lexical loan per function is supported. Use an
ungrouped edit Slice[u32] parameter and keep the backing unused except
for capacity reads until construction. Dedent ends the loan. A private
helper can take edit FixedArena[u32] as its first parameter. Both Pilot
and C use ordinary slice operations and a private u32 cursor.

[observed] Growth of a borrowed Arena can allocate. Try
`laser query effects examples/scroll_owner.lsrk Store.request`
to see where. The query follows function calls and imported bounds.
K locations refer to whole source statements with UTF-8 byte offsets.
The portable analysis excludes assembly, host code and external providers
without a checked bound. The latter block a no_alloc claim.

[observed] Use `laser query checks examples/release_queue.lsrk Pending.take`
for one method’s Tier-1 totals and first outstanding obligation.
Use `laser verify examples/release_queue.lsrk --lean --explain` for the
full verification report. `laser query parents before.lsrk after.lsrk`
compares the immediate enclosing blocks of matching code lines. It reports
unmatched lines and unresolved parents separately. This is a review aid
for indentation edits. It cannot establish equivalent behavior. All three
commands accept `--json`. See [LLP 0034.007](llp/0034.007-agent-authoring.rfc.md#source-level-checks).

[observed] [The scroll store](examples/scroll_store.lsrk) declares indented
records, a pool of retained rows and an arena of pending measurements.
A local such as `var jobs: Arena[Pending]=arena_new(4096)` owns the
storage until the function exits. A reset clears the arena while retaining
capacity. A reply must match the current frame before indexing it. This
is an explicit check in the example. An arena index alone carries no epoch.

[observed] A pool slot retires on removal at the maximum u32 generation.
This preserves the validity of earlier removals within that pool at the
cost of one slot. Callers check `is_live` on the handle returned by
`insert`. See the [storage tests](crates/laser-emit-c/src/storage_tests.rs)
for the generation boundary, capacity, failure and stale-reply cases.
The program keeps all handles inside one pool and one call.

### Local owners in K

[observed] [The two-store example](examples/scroll_owner.lsrk) bundles a
retained pool, a frame arena, a row handle and counters behind one receiver.
Declare the owner before its clients. Initialize each instance at function
scope. A field marked `session` is a u32 or u64 counter shared by instances
of that owner type in one invocation, initialized once at the first instance.

```text
var a: Store=Store()
var b: Store=Store()
if not a.open(height: 32): return false
if not b.open(height: 91): return false
let reply=a.request()
let status=b.redeem(token: reply, value: 999)
return status==10 and b.height()==91
```

[observed] The [K reader](crates/laser-syntax/src/compact/owners.rs) passes
all the fields together as exclusive Beam arguments. The ordinary local
drop rules still apply. Inside the declaration, methods use fields by name.
Clients can copy a nested record between inferred locals or pass it by name
to a method of the same owner type. Bind these results on separate lines.
The reader rejects direct field selection, individual backing arguments,
constructing a private record, and returning an owner or its ticket.

[observed] Different instances of one type can receive each other's tickets.
The example checks identity, frame, bounds and row generation, then duplicate
delivery and supersession. The [replay test](crates/laser-emit-c/src/storage_tests.rs)
compares statuses and both heights with a model that uses event identities.
The issuer and the mailboxes end together when the call returns. Keeping
tickets across calls would require a longer-lived delivery session.
The boundary applies to K clients. The owner implementation and generated
Beam are trusted. This experiment adds no general privacy rule to Beam.

### Host calls and batches

[observed] The experimental native `--owner` build selects one owner in
the entry file. Its [sibling dependencies](llp/0043.016-owner-imports.rfc.md#one-checked-entry)
may contain public records and imports only. Keep executable code in the
entry. The paged variant still requires one file. The compiler generates the [Rust host API](crates/laser-emit-c/src/owner.rs.in)
and a private adapter in the generated C file. The [example](examples/host_turns/lib.rs)
uses no handwritten C, unsafe Rust, native layout or copies of the initializers.

```sh
B="$(mktemp -d)"
target/debug/laser build examples/scroll_owner.lsrk --owner Store --release --lean --emit-abi "$B" --static-lib "$B/libturns.a"
LASER_OWNER_RS="$B/scroll_owner.rs" rustc --edition=2024 -O --test examples/host_turns/lib.rs -L "native=$B" -l static=turns -o "$B/turns"
"$B/turns"
```

[observed] `host::Session::new(n)` owns fixed storage for n slots. `create(i)`
initializes one slot, `destroy(i)` releases it and `restart()` clears all
slots and resets shared counters. A native trap stops the session until
restart. Failed construction releases temporary allocations. Every method
takes exclusive access to the session and selects one slot. A private
message contains a copy of its scalar fields and an `Arc` identity shared
with its session. A worker can return one after teardown. The old message
retains only its marker. K checks whether a same-session reply belongs to
the current logical store. See the [delayed delivery tests](examples/host_turns/tests.rs).

[observed] This build accepts scalar and flat private message arguments
and results. Methods also take read-only and explicitly editable scalar
slices, borrowed for the call. It allows literal state, pools, arenas and handles from initial
insertions. Methods with preconditions are excluded. Checks cover the
Beam program. The [adapter](crates/laser-emit-c/src/owner.rs) is trusted
native code. Build the binding together with the archive using clang, ar
and rustc. Owner builds bypass the ordinary object cache. The public C header
lists the module's ordinary exports. Native owner entry points are private
to the matching Rust binding.

[observed] [The shaping queue](examples/shape_queue.lsrk) uses a different
storage policy. The caller retains a typed route and arrays and lends them
exclusively during mutation. A `slab` declaration makes typed input records
available through a read-only `SlabView`. K also accepts typed top-level
constants and field writes on mutable records. `issue_run` and `claim_run`
serve single calls. `prepare_runs` requires a fresh route and contiguous
run IDs. `claim_runs` produces positions in the shrinking live payload list.
The host applies swap-removals in result order, skipping `u32::MAX`. It owns
target construction and must keep all arrays paired with the same route.
The host decides separately whether a valid result may resume layout.

[observed] [The release queue](examples/release_queue.lsrk) stores FIFO
work as tags and IDs. Build with `--owner Pending --paged`. The host keeps
objects that need destructors. [Reference counts](examples/fragment_refs.lsrk)
distinguish a queued final release from a child dropping a reference.
`plan_release` returns a `Deferral`. Reject a plan unless `accepted` is true.
When `enqueue` is true, queue the ID before installing `next`. On refusal,
discard the plan. Keep the slot exclusively held until commit. Do not run
callbacks or retain a plan across intervening edits. `plan_finish` returns
a `Completion`. On acceptance, remove the slot if `remove` is true, otherwise
install `next`. Both functions borrow no host storage after return. See the
[release-port measurements](llp/0035-exact3-release-port.research.md).

[observed] You can guard an integer field on a copyable record and use it
directly in checked arithmetic. For example, `plan_release` subtracts one
inside `if refs.count>1`. The compiler can reuse this read until a possible
write or call. If verification reports `LEAN_UNTRACKED_FIELD`, bind the
current field to a local **after** the last possible change and guard that
local before using it. See [the limits](llp/0034.007-agent-authoring.rfc.md#guarded-record-reads).

[observed] Use `items[group.last].next=index` to update a row
in an editable record slice, arena or local fixed array. The compiler
checks the row before evaluating the value. Arithmetic, nested fields
and indexed reads work on either side. Bind calls separately.

[observed] A helper can edit a field of a mutable Copy record with
`clear(edit n: c.total)`. Use that record in only one argument.
A normal return writes the field back, including when the result
is false. A trap skips that write. Keep an explicit local if the
caller decides whether to commit. See [the examples and limits](llp/0043.030.001-field-arguments.rfc.md#extent).

### TypeScript and K

[observed] [Executable builds](crates/laser-cli/src/bridge/program.rs) can
start in either language. The default entry is a public K function or a
named TypeScript export called main. Select another function with --entry.
Decimal u32 arguments come from the command line. One byte parameter can
read standard input. Use --lines to call the same session once per LF-delimited
record, excluding the LF. The result is one decimal u32 per call.

```sh
printf 'A\nAA\nBA\n' | target/debug/laser run examples/scripting/main.ts --entry record -- --lines 65
printf 'A\nAA\nBA\n' | target/debug/laser run examples/scripting/app.lsrk --entry observe -- --lines 65
B=$(mktemp -d)
target/debug/laser build examples/utf16_len.lsrk --entry utf16_len --exe "$B/units" --release --guard-sums
printf 'Hello' | "$B/units"
```

[observed] The first example prints 1, 3, 4 and the second prints 2, 5, 7.
The native example prints 5. K executables without a script import use the native toolchain.
A module with `certify` also requires `laser-lean-check` at build time. A script entry uses prebuilt Ibex3, tsc and rustc
to generate a launcher, compile the modules and embed bytecode into one
executable. No application Cargo manifest or Rust host is needed.

[observed] The executable path accepts flat sibling modules with simple
filenames. Import `./text.lsrk` to select K directly. An import of `./text`
resolves to text.ts when present and text.lsrk otherwise. Replace text.ts
with text.lsrk to keep the caller unchanged. TypeScript rejects importing both
implementations of one basename together. Only the selected function or
explicit imports cross the script-to-host boundary. Simple function
declarations and typed arrow constants are supported. In K the leading
import can name a sibling script such as `from "policy.ts" import score`.
The older bridge output mode below retains its fixed filenames.

[observed] TypeScript can import a K module that itself imports sibling K
functions. For example, [main.ts](examples/native_lines/main.ts) imports
[app.lsrk](examples/native_lines/app.lsrk), which calls
[lines.lsrk](examples/native_lines/lines.lsrk). Each command prints 2.

```sh
printf 'first\nsecond' | target/release/laser run examples/native_lines/app.lsrk
printf 'first\nsecond' | target/release/laser run examples/native_lines/main.ts
```

[observed] Only K modules selected directly by TypeScript expose their
public functions and record types to scripts. Shared native helpers are
linked once. For this [multi-file path](llp/0034.002-typed-ibex-modules.rfc.md#native-dependencies-of-script-kernels),
use native K module names and mark every K function in the kernel and its
dependencies `no_gc`. Pass read-only arguments between modules and forward
byte parameters unchanged. Lean is required. The compiler retains runtime
checks and rejects `--guard-sums` on this path.

[observed] A [K entry](examples/script_search/app.lsrk) may import one
TypeScript sibling and functions from K siblings in either order. This
example counts ASCII ‘a’ directly in [K](examples/script_search/counts.lsrk).
Pass 1 to ask [TypeScript](examples/script_search/policy.ts) to include
the other case using the same compiled function. The commands print 2 and 3.

```sh
printf 'aAba' | target/release/laser run examples/script_search/app.lsrk -- 97 0
printf 'aAba' | target/release/laser run examples/script_search/app.lsrk -- 97 1
```

[observed] Importing a script includes Ibex3 even if this particular call
skips the script. The [direct K calls](llp/0034.002-typed-ibex-modules.rfc.md#mixed-imports-in-k-callers)
stay native. They accept scalar inputs and unchanged immutable byte
parameters and return a scalar. Put `no_gc` and `certify` on native
helpers only. Checking and building mixed entries require Lean, including
when the script imports no K. They do not support `--batch-lean` or
`--guard-sums`. Formatting the entry needs no script tools.

[observed] For repeated mixed builds on a trusted local machine, try
[`--cache-mixed`](llp/0034.002-typed-ibex-modules.rfc.md#mixed-executable-object-reuse).
The default compiles native objects in parallel. The experimental flag
also reuses unchanged objects from Sunfish. Checking, including Lean
replay, runs every time. Use a private `LASER_CACHE_DIR` or its default
under your home directory. Unsupported Clang configurations and extra C
includes fall back to compilation. Small projects can be slower with the
flag. Compare `native_objects.reused` in the two JSON reports.

```sh
out=$(mktemp -d)
for pass in first second; do
  target/release/laser build examples/script_search/app.lsrk \
    --cache-mixed --json --exe "$out/$pass"
done
```

[observed] For local setup, run this once in a trusted Ibex3 checkout at
59ad00ab323fce7464acc78cd5fcb7b1ae459902. Use the same rustc version to
link applications. These builds used 1.97.0 and tsc 7.0.2. Set TSC to the
absolute executable path if needed. An ibex directory beside the Laser
binary can supply the same SDK and an optional tsc with its library files.

```sh
CARGO_PROFILE_RELEASE_PANIC=unwind CARGO_PROFILE_RELEASE_LTO=false cargo +1.97.0 build --locked --release --target-dir target/laser-sdk -p ibex-compiler-cli -p ibex-seam -p ibex-vm -p ibex-value -p ibex-heap
export LASER_IBEX_SDK="$PWD/target/laser-sdk/release"
export RUSTC="$(rustup which --toolchain 1.97.0 rustc)"
```

#### Check an edit from either language

[observed] Use `laser check` on the program you are editing. Add `--json`
to see the selected signatures, field layouts, buffer lifetimes and native
certification results. The default entry is `main`.

```sh
laser check examples/script_ranges/main.ts
laser check examples/script_ranges/app.lsrk --json
laser check examples/scripting/app.lsrk --entry observe
laser fmt examples/script_ranges/app.lsrk --readable --stdout
```

[observed] The [program checker](llp/0034.002-typed-ibex-modules.rfc.md#checking-mixed-programs)
uses the same frontend as `run` and `build --exe` for TypeScript files
and K callers importing TypeScript. It needs `tsc` for scripts and Lean
for certified K. It can check the default snapshot mode without the Ibex
SDK, Clang or Rust. Explicit `--buffers=loan` also checks the SDK identity.
The checker stops before native code generation, bytecode compilation,
linking and execution. Runtime number ranges and script effects still need
tests. Formatting preserves a K caller's leading import and needs no script
tools.

[observed] Plain `laser check kernel.lsrk` still checks a K library. Use
`laser check kernel.lsrk --entry main` to check it as a standalone program.

#### Moving a typed search between K and TypeScript

[observed] In [script_ranges](examples/script_ranges), the search takes
a byte view, a `TextRange` and a number. It returns a `Hit` with an index
and a boolean. K supplies both record types to TypeScript.

```ts
import { find_byte, type TextRange, type Hit } from "./kernel";

export function search(data: Uint8Array, window: TextRange, needle: number): Hit {
  return find_byte(data, window, needle);
}
```

[observed] The [K caller](examples/script_ranges/app.lsrk) needs only
`from "main.ts" import search`. The imported signature makes `TextRange`
and `Hit` available in K. Try the three starting points below. Each prints
5 for the first matching byte in the half-open range, using a one-based
answer so zero denotes a miss. The native build needs the Lean checker
because the kernel requests explicit guarantees.

```sh
d=examples/script_ranges
for entry in kernel.lsrk main.ts app.lsrk; do
  printf abcdefg | target/release/laser run "$d/$entry" -- 1 6 101
done
tmp=$(mktemp -d)
cp "$d/main.ts" "$d/app.lsrk" "$d/typescript/kernel.ts" "$tmp/"
printf abcdefg | target/release/laser run "$tmp/app.lsrk" -- 1 6 101
```

[observed] The last invocation uses the [TypeScript implementation](examples/script_ranges/typescript/kernel.ts)
with unchanged callers. Use named flat records of 1–32 required `u32` or
`bool` fields, or a TypeScript interface or object type alias with
`number` and `boolean` fields. Use simple uppercase type names and
lowercase initial field names. The boundary copies declared fields by
value and ignores extras. It requires own data properties and rejects
missing fields, accessors, proxies and invalid scalar values. Scripts
get fresh objects. The byte view keeps its separate buffer policy.
Nested records, aliases of imported type names and optional fields remain
unsupported. Shell arguments and results retain the scalar interface.
See [LLP 0034.002](llp/0034.002-typed-ibex-modules.rfc.md#flat-values).

#### Native and script callers of the same kernel

[observed] In a K kernel imported from TypeScript, `pub fn` selects the
script API. Mark a plain `fn` with `@export_abi` for a native library
entry that stays private in mixed builds. **Compatibility change** If
an existing TypeScript import relied on `@export_abi` alone, add `pub`
to the function. Every public kernel signature must fit the script ABI.
Every function still needs `no_gc` and any explicit claims are checked,
including private ones. The [build matrix](llp/0036.000-kernel-visibility.rfc.md#visibility-by-build)
covers raw bridge mode, standalone entry selection and K imports.

[observed] K supports read-only module data such as
`const FLAGS: Slice[u8]=b"\x00\xff"`. The [grapheme example](examples/grapheme/kernel.lsrk.in)
uses a private Unicode table. A native caller lends output storage for
byte offsets. A script passes just UTF-8 bytes and gets the number of
boundaries, including the endpoint. Empty input returns one. Malformed
UTF-8 returns zero.

[observed] With an Exact3 source archive at
`c412b1a326ed878e4042d514b50f6d5022315b6f` in `$EXACT3`, run the following
from the Laser checkout. The [generator](examples/grapheme/prepare.rs)
adds the table and names of the classes to the kernel in a new directory.
The standalone command needs the Lean checker. The two mixed commands
also use the Ibex SDK described above. Each prints 5.

```sh
tmp=$(mktemp -d)
rustc --edition 2024 -O --crate-type rlib --crate-name exact_text_tables \
  "$EXACT3/text/tables/src/lib.rs" --out-dir "$tmp"
rustc --edition 2024 -O examples/grapheme/prepare.rs \
  --extern exact_text_tables="$tmp/libexact_text_tables.rlib" -o "$tmp/prepare"
"$tmp/prepare" "$tmp/app"
printf '👩‍💻abc' | target/release/laser run "$tmp/app/kernel.lsrk" --entry count
printf '👩‍💻abc' | target/release/laser run "$tmp/app/main.ts" --buffers=loan
printf '👩‍💻abc' | target/release/laser run "$tmp/app/app.lsrk" --entry inspect --buffers=loan
```

[observed] The [Exact3 comparison](llp/0036-exact3-graphemes.research.md)
covers synchronous segmentation. Production Exact3 still runs Rust.

[observed] To profile [private calls](llp/0036.002-private-calls.rfc.md)
in a standalone K archive, use a separate output directory.

```sh
target/release/laser build "$tmp/app/kernel.lsrk" --release --lean \
  --inline-records --emit-abi "$tmp/native" --static-lib "$tmp/native/libclusters.a" --json
```

This uncached experiment asks the C compiler to inline small private
record results used in loops. `trusted_inline_record_hints` lists selected
helpers, which can be empty. Inspect the object to see which calls
survive. Lean checks the same portable program and the native compiler
remains trusted. Omit the flag for the ordinary build. This experiment
excludes assembly alternatives, script builds and owners.

[observed] For a Rust caller that already reserved space, the experimental
[checked output binding](llp/0036.003-output-prefix.rfc.md) can append
directly to a vector. Build the bindings and archive together.

```sh
target/release/laser build "$tmp/app/kernel.lsrk" --release --lean \
  --prefix-output boundaries --inline-records --emit-abi "$tmp/writer" \
  --static-lib "$tmp/writer/libclusters.a" --json
```

For inputs shorter than `u32::MAX` bytes, this is one way to call
the generated function. The successful count includes the end offset.

```rust
let limit = text.len() + 1;
let mut offsets = Vec::with_capacity(limit);
let n = boundaries_append(text.as_bytes(), &mut offsets, limit)?;
assert_ne!(n, 0); // A valid string and enough space for every byte.
```

The binding never grows the allocation. The limit counts spare elements.
An error or `Ok(0)` leaves the original length and elements intact, but
spare storage may have changed. This uncached profile requires a standalone
export with shared bytes, a write-only editable u64 slice and a u32 count.
Stores must start at zero and advance consecutively. Any positive return
must match the number of stores. The normal slice API in **this archive**
also enforces these conditions. Omit `--prefix-output` for ordinary
semantics. JSON reports the native checks under `trusted_output`.
Lean does not verify the generated native code or Rust binding.

#### Embedding in an existing host

[observed] The [bridge command](crates/laser-cli/src/bridge/mod.rs) builds
[one example](examples/scripting) from either starting point. Set TSC to the
absolute path of the TypeScript compiler if tsc is outside PATH.

```sh
B=$(mktemp -d)
target/debug/laser bridge examples/scripting --out "$B/out" --release
```

[observed] In [main.ts](examples/scripting/main.ts), TypeScript can
`import { count_byte, field_bits } from "./kernel"`. The compiler generates
kernel.ts from the public ABI of [kernel.lsrk](examples/scripting/kernel.lsrk).
Move an implementation from kernel.ts into kernel.lsrk and keep main.ts
unchanged. Only the generated module goes into the output directory. The
source directory stays intact. For a TypeScript entry point, omit app.lsrk.

[observed] In the optional [app.lsrk](examples/scripting/app.lsrk), use
`from "main.ts" import record, width` on the first line. The compiler uses
strict tsc declarations and checks the erased parameter lists. Use plain
named synchronous function exports with up to eight arguments and a
u32, boolean or flat record result. A number must be integral in the u32 range. One argument may
be an immutable Slice[u8] exposed as Uint8Array. The experimental VM
uses a 64 MiB heap cap, which also limits the size of a loan.
Script callers can forward
that parameter unchanged. TypeScript can pass live subarrays to K.
All kernel functions must declare no_gc. Apps cannot declare it. The
optional --guard-sums switch versions eligible native reductions in
claim-free launcher builds.

[observed] Standalone programs and K kernels imported into TypeScript can
request `certify no_alloc, no_trap` or `bounds_eliminated`. The compiler checks
every requested property in a selected module, including private helpers,
before emitting the launcher. `--json` and the bridge schema list
`native_certification` with `scope` set to `native_body_under_requires`.
Only explicit export claims appear in `exports[].obligations_proved`.
Runtime checks stay in place, including entry preconditions. Bounds
elimination describes the verified IR. A separate compiler analysis checks
allocation effects across calls. Claims exclude marshalling, launcher memory,
script execution and the VM. Modules that import scripts cannot declare them.

[observed] Run `laser verify file.lsrk --lean --explain` or
`laser audit file.lsrk --lean --json` to check source `ensures` clauses.
Both fail on an unproved or unsupported clause. Inspect `postconditions_ok`
and the per-clause verdicts separately from `certify_ok`. The Tier-1 progress
score can still show work that Lean resolved. Building checks the explicit
`certify` requests. A successful build alone says nothing about the function's
promised result. Verification covers portable K. Assembly is outside its scope.

[observed] For a single portable K file without imports, try
`laser build examples/island_roots.lsrk --lean --emit-abi out --json`.
The native build lists each function in `portable_k.functions`.
An empty `lean_ensures` means no request. `NotEvaluated` means this build
has no Lean verdict mapped to that clause. `Unknown` marks missing source
information. The independent Lean audit can report `Unsupported`,
`Unproved` or `Proved`. A proof applies on normal return in CheckIr under
entry assumptions. The count in this example says nothing about cell values.

[observed] The generated C, Rust and header comments now name CheckIr sites.
Residual sites are separate from entry guards. `--tier1-only` remains
unverified. Check the process exit first, then `portable_k.output_writes`
for requested ABI files, inline headers and archives. An incomplete write
can still exit zero. A rejected build gives no new success report. Existing
files and cache hits supply no evidence for this invocation.

[observed] A helper can establish an index bound for its caller. For example,
save this as `last.lsrk` and run `laser verify last.lsrk --lean --explain`.

```text
fn last(bytes: Slice[u8]) -> u32:
  facets no_gc
  requires bytes.len>0
  ensures result<bytes.len
  return bytes.len-1

@export_abi
pub fn read(bytes: Slice[u8]) -> u32:
  facets no_gc
  certify no_alloc, no_trap, bounds_eliminated
  requires bytes.len>0
  let index=last(bytes:)
  return as_u32(bytes[index])
```

[observed] The public guard remains. Changing the helper to return
`bytes.len` breaks its promise and the caller's bounds proof. This works
for [selected integer contracts](llp/0034.007-agent-authoring.rfc.md#reusing-a-helper-result)
on earlier local helpers with read-only arguments.

[observed] The output includes the native archive liblaser_bridge.a,
kernel.h, laser_rt.h and [generated Rust session code](crates/laser-cli/src/bridge/session.rs.in)
in bridge.rs. A Rust host still needs to link the archive and use Ibex3
(checked at 59ad00ab323fce7464acc78cd5fcb7b1ae459902). Compile the generated
directory's main.ts with ibex_compile::compile_file_with_exports and
is_typescript enabled. Load the matching bytecode with
`bridge::Session::new(ibc)`. The runtime uses ibex-heap, ibex-value,
ibex-seam and ibex-vm. Ordinary K builds omit all of them.

```rust
let data: std::sync::Arc<[u8]> = [10, 2, 10, 3].into();
assert_eq!(session.ts_record(data.clone(), 10), Ok(2));
assert_eq!(session.k_observe(data, 10), Ok(7));
```

[observed] Buffer behavior changed with the experimental v1 schema.
Scripted executables and newly generated host bindings use
`--buffers=snapshot` by default. A script can retain or mutate that
private copy. Writes leave the original unchanged. Applications requiring
immutable, expiring bytes must explicitly select `--buffers=loan`. This
mode shares the Arc backing until return and detaches all views. It
requires a matching audited Ibex SDK. The compiler compares its build-time
LASER_AUDITED_IBEX_DIGEST with the actual SDK identity. A mismatch rejects
the build. Native-only executables have no buffer profile or Ibex dependency.

[observed] The generated laser-api.json describes ordered arguments,
u32 domains, failure type, effects and buffer lifetimes. Both signs of
zero become u32 zero. Executable builds bind the bytecode and wrappers
at build time. Add `--seal` to the bridge command to emit main.ibc
and laser-bundle.json for an embedded host. Loans imply this option.
Use `laser bridge "$B/out" --check "$digest"` with the bundle digest
returned by the build before linking. Sealed sessions reject different
bytecode before evaluation. Unsealed snapshot bindings allow the host
to compile its own trusted bytecode. These hashes track identity only.
The host remains responsible for the SDK, final linkage and trusted scripts.

[observed] A session owns one VM and roots its exports. Module state persists
across calls on one thread. An
uncaught throw, bad result, failed native call or exhausted VM budget retires
the session. Reset reloads the original module. Previous host effects remain.
Use trusted synchronous modules. Fuel covers VM execution and does not
bound native work. This experiment omits async integration, user-defined
types and arbitrary module graphs.

### Native kernels

[observed] [Stereo history](examples/pcm_history.lsrk) uses an arena of
stereo frames and accepts `Slice[f32]` for input and `edit output: Slice[f32]`
for caller-owned results. Build with `--owner History`. Call `prepare` before
writing. It fills the arena once, keeping the old contents on failure. Read
and write operations work in whole frames and ignore a trailing odd sample.

[observed] The ring splits each wrapped operation into at most two continuous
ranges. For an experimental native build, add `--guard-loops` to the
`--owner` command. The [C emitter](crates/laser-emit-c/src/guard_loop.rs)
can test a straight-line copy loop once before its first write. It checks
both endpoints of each affine unsigned index and each intermediate operation
in widened arithmetic. Any failure runs the original checked loop from the
beginning, preserving writes before a trap. Zero trips evaluate no endpoints.
The JSON fields `backend_guarded_loops` and `backend_guarded_checks` report
this specialization separately. Lean covers the original IR. The native
guard transformation belongs to the trusted backend. It defaults off and
the emitter disables it when forcing or auditing checks.

[observed] [Edit distance](examples/levenshtein.lsrk) takes two byte slices.
It uses two arena rows sized to the shorter word. Each cell stores its usual
distance plus the number of columns remaining. This removes the addition on
the horizontal dependency. The final column has no bias. The C backend
[caches borrowed arena addresses](crates/laser-emit-c/src/arena_loop.rs)
outside counted loops with stable storage. It leaves size checks under the
usual verification policy. The C emitter hints at eight-way unrolling for
small scalar scans with proven accesses. The [tests](crates/laser-emit-c/src/storage_tests.rs)
cover changes to storage inside a loop and compare checked and optimized
code on both sides of the inline capacity.

[observed] The [integer loop](examples/loops.lsrk) uses a local
`FixedArray[u32, 10000]`. The host supplies a random row for each call.
The inner addition is checked. In standalone K builds with `--guard-loops`,
the [remainder lowering](crates/laser-emit-c/src/bounded_rem.rs) can replace
a loop index modulo an immutable unsigned parameter with reciprocal
multiplication. It currently selects zero-based u32 ranges with literal
ends from 128 to 65536. It checks for division by zero at the original
site, retains a fallback for larger dividends, and leaves the mask alone.
`backend_bounded_remainders` counts these transformations. This experimental
command requires `--emit-abi` and bypasses the normal object cache.

[observed] The separate `--guard-sums` flag lets [the C backend](crates/laser-emit-c/src/guard_sum.rs)
bound a checked u32 sum before entering the loop. It only matches a private
scalar or a stable fixed-array cell. The backend computes the maximum
increase in u64 and selects the original loop whenever it cannot establish
room. Only the selected outer addition loses its per-iteration overflow
check on the fast path. The native guard is outside the Lean certificate.
`backend_guarded_sums` counts this subset of `backend_guarded_loops`.
Use either flag alone or both together. Forcing or auditing checks disables
both. Both experimental builds use the standalone native path.

[observed] The K compiler on main integrates the Beam compiler changes
through [cb0d3ba4](https://github.com/ccheever/laser/commit/cb0d3ba49991c93f0f9986cbc841122979a31acb).
Beam's Phase 19 plan and this branch's systems research independently
took number 0034. In this tree LLP 0034 denotes the K research.
The upstream [Phase 19 plan](https://github.com/ccheever/laser/blob/cb0d3ba49991c93f0f9986cbc841122979a31acb/llp/0034.000-phase-19-plan.rfc.md)
remains in Beam history alongside the [Phase 19 research](https://github.com/ccheever/laser/blob/cb0d3ba49991c93f0f9986cbc841122979a31acb/llp/0034-post-phase-18-reassessment-and-phase-19-options.research.md).
The Phase 19 reviews in this tree refer to those Beam documents.

[observed] Portable ABI builds, verify and audit require a working
Lean checker by default. An explicit LASER_LEAN_CHECK takes precedence.
An invalid path fails. The development opt-out is `--tier1-only`.
Generated portable ABI artifacts in that mode are marked UNVERIFIED.
The separate run, executable and bridge experiments retain checked
operations and reject certification claims. Assembly has its own trusted
mode. The verifier covers the portable source.

[observed] [Myers](examples/myers.lsrk) adapts [Beam Target D](llp/0033-target-d-levenshtein-benchmark-and-simd-movemask.research.md)
to K. It compares bytes, uses fixed storage for lengths through 1,024 and
a one-row fallback for longer inputs. As in [the existing K implementation](examples/levenshtein.lsrk),
U32_MAX signals failure to allocate or an unsupported length of at least
2,147,483,647. The original K implementation remains available for the
row-by-row algorithm comparison. The [Beam benchmark](targets/target_d_levenshtein/bench.sh)
uses historical generated files. Rebuild from the current Beam sources
to test the updated length and allocation failure handling.

[observed] For the sum of two byte predicates the [native checker](crates/laser-emit-c/src/checked_pair.rs)
ties the proposed guard to the same typed loop and compiler options.
The true path skips only the outer addition check. The
[arithmetic lemma](lean/LaserCheck/LaserCheck/GuardedPair.lean) bounds
every prefix. Run `lake env lean LaserCheck/GuardedPair.lean` from
`lean/LaserCheck`. This lemma is independent of the original Lean mask.
The plan checker, lowering, ABI and native compiler remain trusted.
`trusted_opt.validated_pair_sites` identifies the affected sites in the
standalone ABI build report.

[observed] [UTF-16 length](examples/utf16_len.lsrk) requires valid UTF-8.
A Rust caller can pass `value.as_bytes()` from a `&str`. The byte slice by
itself does not establish validity. The function counts leading bytes and
adds one unit for each four-byte character. Pilot and C both convert false
and true to 0 and 1 for the integer casts here.

```sh
target/debug/laser build examples/utf16_len.lsrk --guard-sums --release --lean --emit-abi "$B" --static-lib "$B/libtext.a" --json
target/debug/laser build examples/loops.lsrk --guard-loops --guard-sums --release --lean --emit-abi "$B" --static-lib "$B/libloops.a" --json
target/debug/laser build examples/levenshtein.lsrk --release --lean --emit-abi "$B" --static-lib "$B/libdistance.a"
target/debug/laser build examples/myers.lsrk --release --emit-abi "$B" --static-lib "$B/libmyers.a" --json
target/debug/laser build examples/pcm_history.lsrk --owner History --release --lean --emit-abi "$B" --static-lib "$B/libpcm.a"
```

[observed] This is a single-module experiment. It excludes imports, type
declarations other than records, slabs and owners, and multiline expressions. Layout diagnostics use K lines.
Downstream diagnostics refer to the generated Beam buffer before formatting.
`lower-k` checks K names and types before printing a formatted view.
Build the original `.lsrk` file. Compiling a saved view as Beam
selects different language rules, including how writable arguments
are passed. The canonical language remains the
one described in [LLP 0011.000](llp/0011.000-laser-v2-core-spec.spec.md).

### Experimental ThinLTO for Rust consumers

[observed] Give a compatible LLVM linker the opportunity to optimize
across a K call. Use Clang, `llvm-ar`, the Lean checker and a new or empty
output directory. The archive must sit directly inside it.

```sh
B=$(mktemp -d)
target/debug/laser build examples/line_hash.lsrk --release --thin-lto \
  --emit-abi "$B/hash" --static-lib "$B/hash/liblines.a" --json
```

[observed] The bundle includes C, headers, Rust bindings and an archive of
LLVM bitcode. Compile the Rust caller with `-C linker-plugin-lto` and a
linker that can read both producers' IR for the same target. Test the
linked program. Archive creation alone cannot check the final linker or
guarantee inlining. If the toolchain cannot consume bitcode, omit
`--thin-lto` and rebuild in a separate directory.

[observed] If a Rust host relies on catching panics, test recovery inside
the integrated program. On macOS arm64, an Exact3 test with host linker-plugin
LTO aborted during unwinding even in a Rust-only control. Ordinary objects
and the system linker passed. The same K archives also passed when we
omitted the host flag. See the [fault tests and toolchain versions](llp/0035.002-native-boundary.rfc.md#interrupting-a-completed-transfer).

[observed] This mode supports a single portable K module with exported
functions. Lean checks the portable IR. Clang and the final link remain
trusted. Owners, assembly selection, executables and wasm use separate
builds. See the [measurements and limits](llp/0035.002-native-boundary.rfc.md#opt-in-bitcode-archives).

### Inline assembly in K

[observed] A small scalar function can put a target implementation directly
under its signature. Its ordinary K body is required. Callers use the same
function in every mode. This is the actual [game page example](examples/marked_span.lsrk).

```text
fn trailing(x: u64) -> u64:
	unsafe asm arm64 "rbit {tmp}, {x}" "clz {out}, {tmp}"
	facets no_gc
	return as_u64(ctz64(x))
```

[observed] For [both supported targets](examples/native_bits.lsrk), build a
library in either mode. Use the first build in actual tests. Compilation
alone runs no comparisons.

```sh
B=$(mktemp -d)
target/debug/laser build examples/native_bits.lsrk --check-asm --release --emit-abi "$B/check" --static-lib "$B/check.a" --json
target/debug/laser build examples/native_bits.lsrk --asm --release --emit-abi "$B/native" --static-lib "$B/native.a" --json
```

- The default build, Pilot and Lean use portable K. Verification covers
  that body only. Neither native mode uses the portable object cache,
  certification or proof-based removal of checks.
- `--check-asm` runs both implementations on each call, including private
  helpers. A difference returns `ContractViolation` before publishing the
  helper result. Earlier writes by its caller can remain visible.
- `--asm` trusts the author to return the same bits on every input. The
  [emitter](crates/laser-emit-c/src/assembly.rs) inlines private helpers.
  Both modes require a matching host variant for every annotated function
  and a standalone module without owners, imports or loop guards.

[observed] Write one line per target before facets. Quote each instruction
separately. The [parser](crates/laser-syntax/src/compact/assembly.rs) accepts
1–12 instructions on 1–6 immutable inputs of the same width as the result
(`u32` or `u64`). Use `{x}` for an input named x. Write `{out}` and optional
`{tmp}` before reading them. The compiler assigns registers. The reference
must return on every path and use total scalar operations, including explicit
wrapping arithmetic and the four bit scans. User calls, memory and contracts
belong in the caller.

| Target | Accepted forms |
| --- | --- |
| `arm64` | Destination first. `mov rev rev16 rbit clz cls neg mvn`, three-register `add sub eor orr and bic orn eon mul lslv lsrv asrv rorv`, four-register `madd msub`, immediate `ror lsl lsr asr`. Only u64 supports `rev32 umulh smulh`. |
| `x86_64` | Source first. `mov`, in-place `bswap neg not`, two-register `xor and or add sub imul`, immediate `rol ror shl shr sar`. |

[observed] Use decimal shifts from zero through width minus one. The compiler
supplies register widths and immediate prefixes. No raw bytes, memory
operands, branches, named hardware registers, directives or SIMD templates.

[inferred] Start with [portable bit scans](examples/field_widths.lsrk) when
they express the work. `clz32`, `clz64`, `ctz32` and `ctz64` return a `u32`
count, including the full bit width on zero. Compare the surrounding loop
before keeping an override. An opaque instruction can prevent vectorization.
See [bit reversal](examples/bit_reverse.lsrk), [field widths](examples/bit_width.lsrk)
and [multiply high](examples/range_map.lsrk).

## Start here

- [LLP 0011: Laser v2 — An Agent-Native, Verifiable Systems Language Built to Pair with `ibex3`](llp/0011-laser-v2-ibex3-systems-partner.rfc.md) (active v2 RFC, Pass 1 & Pass 2 panel-reviewed)
- [LLP 0011.000: Laser v2 Core Language, Canonical Syntax (Beam), & `TypedIR` Spec](llp/0011.000-laser-v2-core-spec.spec.md) (Phase 0 syntax trial winner + Phase 1 implementation spec)
- [LLP 0012: Prior Art Synthesis for Laser v2](llp/0012-laser-v2-prior-art-synthesis.research.md) (10 focused language studies: Go, Zig/TigerBeetle, Erlang/BEAM/Gleam, Blood, Austral, Hylo, SPARK/Ada, Midori/Singularity, Pony, Odin/Roc)
- [LLP 0013: Foundational Papers Synthesis & Engineering Guide for Laser v2](llp/0013-laser-v2-foundational-papers-guide.research.md) (8 thematic literature clusters covering 22+ primary academic & industry papers)
- [LLP 0000: Project overview and design status](llp/0000-fire.explainer.md)
- [LLP 0000.000: The Five Goals of Laser](llp/0000.000-fire-goals.principles.md)
- [LLP 0003: Prior-art research synthesis](llp/0003-prior-art-lessons.research.md) (historical archive)

<!-- BEGIN CDCSTACK MANAGED BLOCK -->
<a id="working-on-fire"></a>

## Working on Laser

This project uses [cdcstack](https://github.com/ccheever/cdcstack):
[rules](rules/RULES.md), a [scope fence](rules/NOT-DOING.md),
[LLPs](llp/0000-fire.explainer.md), and [filesystem issues](docs/issues.md).
The language design is a Draft RFC; it describes the intended toolchain.

Run repository checks with Node.js 24+ and Python 3 (no dependency install needed):

```sh
npm run check
node scripts/issue.mjs new "Issue title" --systems "Compiler"
```

Checks inspect tracked files; add new files to git before validating them.
One CI check, `caps`, runs budgets, caps tests, issue formatting, and LLP validation.
Project-local LLP, style, panel, and orchestration skills are installed for Codex
and Claude Code. See [AGENTS.md](AGENTS.md) for the working conventions.

Upstream pins and file hashes are recorded in
[the cdcstack receipt](.cdcstack/receipt.json) and
[the LLP skills receipt](.llp/skills-receipt.json).
<!-- END CDCSTACK MANAGED BLOCK -->

## License

MIT. See [LICENSE](LICENSE).
