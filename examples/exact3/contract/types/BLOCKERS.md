# Contract types

## Resolved during compiler update 5

At 09:17 the compiler changed during root and calls runs. With
91ed8193 and the previous Lean checker, native and Wasm both
reported `base_scale10 (function 1), declared on K line 11: Lean
cutpoint check failed. Function not proved. See loops on K lines
14, 18.` The unchanged reproducer passed on both targets after
the checker was rebuilt at 09:19. From this directory, reproduce
the check using the current environment and snapshot 006.

```sh
source "$LANE_ROOT/lane-env.sh"
out="$LANE_ROOT/scratch"
sed -n '12,32p' vendor/base/number.lsrk >"$out/scale10.lsrk"
cat >>"$out/scale10.lsrk" <<'EOF'

@export_abi
pub fn ct_probe_scale(x:u32) -> u32:
	var a: FixedArray[u32,120]=fixed_new()
	a[0]=1
	return base_scale10(edit a:,used: 1,exponent: x%300)
EOF
"$LASER" build "$out/scale10.lsrk" --release --lean -o "$out/scale"
"$LASER" build "$out/scale10.lsrk" --release --lean --target=wasm32 -o "$out/scale.wasm"
```

## Friction

### Shared imports on compiler 3214567e

The [sibling experiment](oracle/imports.json) passed 53 public
records and 237 fields, including a round trip through the reader
for every record. Boolean fields work on individual records. The
`flag_use.lsrk` and `arena_use.lsrk` examples now check. Older
compiler diagnostics below are historical.

The `key_use.lsrk` and `choice_use.lsrk` reductions under Other
signatures and layouts still give LSR0203, `argument 1 is neither
a scalar nor a slice`. Both providers pass separately. Keep
handle and sum operations local or pass checked integer IDs and
tags. An edit loan of a shared arena works on both targets. For
example, use the existing pair.lsrk below with these two files.

```
// arena.lsrk
from "pair.lsrk" import Pair
pub fn append(edit rows: Arena[Pair], n: u32) -> bool:
	return rows.push(Pair(n: n))
// arena_use.lsrk
from "pair.lsrk" import Pair
from "arena.lsrk" import append
pub fn test_ct_arena() -> bool:
	var rows: Arena[Pair]=arena_new(0)
	if not append(edit rows:,n: 11): return false
	return rows.at(0).n==11
```

The schema and the signature reader each define CtSignature.
The schema and the syntax input each define CtExpansion.
`laser check both.lsrk` fails on the second import with
`K line 2: invalid or duplicate imported name`. A module
qualifier would allow one consumer to name both. Today the
two consumer tests run separately and the scratch join qualifies
only the service definitions.

```
// left.lsrk
pub record CtSignature:
	params: u32
	result: u32
// right.lsrk
pub record CtSignature:
	generation: u32
	result: u32
// both.lsrk
from "left.lsrk" import CtSignature
from "right.lsrk" import CtSignature
pub fn read(s: CtSignature) -> u32:
	return s.result
```

### Arena operations at the Wasm boundary

The checker needs the syntax lease and its arenas to remain with
the K caller. A sibling call with an arena works. Promoting the
same signature to the public root of the combined library fails
when generating a host export. Run `laser build arena_root.lsrk
--target=wasm32 --release --lean -o arena-root.wasm` with this file.

```
// arena_root.lsrk
pub fn length(edit rows: Arena[u32]) -> u32:
	return rows.len
```

```
error: arena_root.length: Wasm Arena, Pool and Handle values must stay inside a call. Export a function that operates on caller slices.
```

At 613b033643 the failing symbol was `ct.ct_input_ambiguous`.
The build now stages both arena operations as private functions
in the flat root. They stay public in their original K module.
An explicit distinction between K visibility and host exports
would let the assembler carry those declarations unchanged.

### Earlier import results

Update 3 (2f0700f0) resolves the imported Pair example on native
and wasm32. The earlier output below describes the original failure.
A record result needs the explicit import in both files. Without it
the reduction in result.lsrk now reports `LSR0203 missing type Pair`.
Adding `from "pair.lsrk" import Pair` fixes it. Retesting key_use
and choice_use still yields LSR0203. The public bool field failed on
that revision and passes on 3214567e. The next reductions retain
the earlier diagnostics for comparison.

### Literal messages

The compiler reported LSR1013 on a rebindable slice selecting a
diagnostic. I wanted to choose one of several static messages and then
write it once. Calling the writer directly from each branch works.
The six-file release and replay checks pass with this spelling.

### Layout imports before update 3

Rust Frame::find and Scope::lookup share a Frame. The equivalent small
case below runs with laser check app.lsrk.

```
 // pair.lsrk
pub record Pair:
	n: u32
 // count.lsrk
from "pair.lsrk" import Pair
pub fn count(p: Pair) -> u32:
	return p.n
 // app.lsrk
from "pair.lsrk" import Pair
from "count.lsrk" import count
pub fn run(n: u32) -> u32:
	return count(Pair(n: n))
```

```
app.lsrk:   [LSR0203] Error line 2:1 (29..59): public symbol count.count cannot be imported into K because argument 1 is neither a scalar nor a slice
    hint: Keep the call in its defining module or expose a scalar result with scalar or slice arguments.
```

I want a call with an explicitly imported nominal record. I used
scalar/slice entry points and local projections. Join the owner and
helpers for arena or record signatures.

### Loop bounds and imported certificates

Copying a folded URL error in src/url.rs needs the payload length.
`laser verify len.lsrk --lean` on this reduction fails.

```
record Local:
	n: u32

pub fn run(n: u32) -> u32:
	facets no_gc, fuel
	let p=Local(n:)
	var seen: u32=0
	for i in 0..<p.n:
		seen+=1
	return seen
```

```
len.run (function 0), declared on K line 4: Lean cutpoint check failed. Function not proved.
[LEAN_CUTPOINT_FAIL] run (line 4:1 (23..49)) [fn_cutpoint]: Lean Checker rejected function `run` cutpoints or acyclicity check (entire function mask revoked fail-closed)
```

I wanted `0..<result.length`. I used `let n=result.length` followed by
`0..<n`. The compiler suggested this change. The proof then succeeds.
The initial import of base_validate also refused a no_alloc claim
with `K_ALLOC_IMPORT`, `the imported interface lacks a checked no_alloc bound`.
The provider has no such claim. I kept portable Lean verification and
checked allocation separately. No compiler changes requested for this.

### Missing import reaches execution

The src/frame.rs retry test called ct_frame_push_name in a consumer
that imported ct_frame_new from the same provider. K accepted it without
an explicit import. Here is the reduction at dc92ac9b.

```
// api.lsrk
pub fn visible(n: u32) -> u32:
	return n

pub fn missing(n: u32) -> u32:
	return n+1
// use_api.lsrk
from "api.lsrk" import visible
pub fn test_call() -> bool:
	return missing(visible(2))==3
```

`laser test use_api.lsrk` printed

```
  FAIL test_call: pilot=Err("Trap(Unsupported(\"binary operand type mismatch\"))") arm1=`test_call 0 0` arm2=`test_call 0 0`
3-arm parity test use_api.lsrk: 0/1 passed (Native -O3 == ASan/UBSan == Pilot) in 844.72 ms
```

I added explicit named imports for prepare and push_name. The frame
case then passed 1/1 on three arms. I want an unbound-call diagnostic
before native lowering.

### Allocation claim across a text import

A reduced version of URL input validation uses text.lsrk from base
snapshot 002. Run `laser verify claim.lsrk --lean`.

```
from "text.lsrk" import base_validate
pub fn check_text(s: Slice[u8]) -> u64:
	facets no_gc, fuel
	certify no_alloc
	return base_validate(s)
```

```
  K_ALLOC_IMPORT  check_text → text.base_validate  (claim line 5:2 (117..140))
  the imported interface lacks a checked no_alloc bound
  check the provider and its exported contract
  claim.check_text (function 0), declared on K line 2: failed certify no_alloc (includes callees)
```

A provider with a checked bound would allow this client claim.
The port leaves the provider unchanged and makes no transitive
no_alloc claim. The test runner keeps Lean verification enabled.

### Growth syntax

The index in src/frame.rs grows to accommodate later bindings.
The reduced case asks for the usual assignment form.

```
pub fn grow(n: u32) -> u32:
	var cap: u32=n
	cap*=2
	return cap
```

```
multiply.lsrk: K line 3: invalid assignment target
```

The port uses `cap=cap*2` with a checked upper limit before doubling.

### Layout experiment and remaining joins at dc92ac9b

At dc92ac9b the two consumers generated by oracle/schema.py each
constructed all 40 records with different values and read every one
of the 153 fields. All 40 tests passed on native, sanitizer and
Pilot. The native graph built with Lean. The declaration import
removes the join for scalar and slice entry points in the lead.
The initial standalone test hit `ar: illegal option -- D` with the
system archiver. The normal check.sh selects llvm-ar and passed.

For a result such as a CtResult from a type constructor, use the
pair.lsrk declaration above with these siblings.

```
// make.lsrk
from "pair.lsrk" import Pair
pub fn make(n: u32) -> Pair:
	return Pair(n: n)
// result.lsrk
from "make.lsrk" import make
pub fn run(n: u32) -> u32:
	let p=make(n)
	return p.n
```

`laser check result.lsrk` reported

```
result.lsrk:   [LSR0203] Error line 1:1 (0..28): public symbol make.make cannot be imported into K because its result is not scalar
```

For the shared stores used by the driver and sink, a borrowed arena
also forces a join.

```
// borrow.lsrk
pub fn size(a: Arena[u32]) -> u32:
	return a.len
// call.lsrk
from "borrow.lsrk" import size
pub fn run(n: u32) -> u32:
	var a: Arena[u32]=arena_new(0)
	return size(a)
```

`laser check call.lsrk` reported

```
call.lsrk:   [LSR0203] Error line 1:1 (0..30): public symbol borrow.size cannot be imported into K because argument 1 is neither a scalar nor a slice
```

The desired signatures pass records and stores directly. Current
native entry points return scalar status and indices and borrow
slices. Join the helpers when a record signature must be retained.

Even the working scalar version needs a join with explicit targets.
This uses pair.lsrk from the first reduction.

```
// accessor.lsrk
from "pair.lsrk" import Pair
pub fn read(n: u32) -> u32:
	let p=Pair(n:)
	return p.n
```

`laser check accessor.lsrk` accepted two modules. Both
`laser build accessor.lsrk --lean --release --target=wasm32` and
the same command with `--target=native64` printed

```
--target requires a standalone K or Beam source file
```

The desired target builds consume the same graph as native.
For now the joined build removes import lines and includes each
provider exactly once.

### Other signatures and layouts at 378c10b8

Retested the above record, arena and target cases on 378c10b8.
The same restrictions apply. An unsupported imported call can also
yield LSR0102 where the call appears. The next reductions use the
same pair.lsrk as above.

```
// key.lsrk
from "pair.lsrk" import Pair
pub fn index(key: Handle[Pair]) -> u32:
	return 0
// key_use.lsrk
from "key.lsrk" import index
pub fn read(n: u32) -> u32:
	return n
```

```
// choice.lsrk
pub sum Choice:
	First
	Second
pub fn selected(c: Choice) -> u32:
	return 1
// choice_use.lsrk
from "choice.lsrk" import selected
pub fn read(n: u32) -> u32:
	return n
```

Both providers pass `laser check` alone. Checking either consumer
reports `LSR0203` with `argument 1 is neither a scalar nor a slice`.
Replacing `selected` with `Choice` in the import reports `this
declaration is outside the supported import surface`. With just the
sum in choice.lsrk the parser expects a nonempty function or block.
Keep handles with the store and use the fixed integer tag projections
of shared.lsrk across files. Join calls that must take the typed value.

PlanText has a Boolean. A public layout of that kind also fails.

```
// flag.lsrk
pub record Flag:
	ok: bool
// flag_use.lsrk
from "flag.lsrk" import Flag
pub fn valid(ok: bool) -> bool:
	let f=Flag(ok:)
	return f.ok
```

`laser check flag_use.lsrk` reports `public record fields require a
fixed-width integer`. The localized string provider includes the
original Plan scanner declarations locally in the build. Do not edit
the Plan layout to get an import.

### Record constructor loop

A nested scan of argument offsets in the constructor replay produced
`Lean cutpoint check failed. Function not proved.` on Wasm. A helper
with its own loop bounds, ct_rc_offset in oracle/rec_cases.lsrk,
passes. The nested loop would have kept the one-use scan inline.
The first unchanged audit copy correctly failed before any change
was seeded.

### Syntax indentation

The upstream syntax provider uses two spaces. Inserting its functions
after tab-indented lead code gave `K line 25: mixed indentation. Use
one tab or two spaces per level throughout the file`. This reduction
illustrates the two otherwise valid units.

```
fn ct_prior() -> u32:
	return 1
fn cs_next() -> u32:
  return 2
```

A joined build would ideally respect indentation per module. For now
the staging helper replaces pairs of leading spaces with tabs only in
scratch. Both native and Wasm build the selected declarations.

## Compiler update

At 378c10b8 system ar can build static libraries. The solver still
needs a local bound for a computed range such as rows.len/6. The
strings scan first gave Lean cutpoint failures for functions 17, 20
and 23. Binding count before each loop fixed all three. The silent
findings report lists three unchecked invariants in vendored route
sources. None of those files is in the current production manifest.
These diagnostics predate the route corrections below.

The route snapshot at ff3c572c6 includes the invariant corrections.
The placeholder replay initially failed the Wasm Lean cutpoint check
in ct_ph_case and its callers. Moving the error loop from below the
zero/materialize branch into ct_ph_check_errors fixed certification.
The production code was unchanged.

### Event requests

A suppressed refresh binding returned zero, which is also success for
one slot. Waiting indefinitely for the end marker in the adapter
could let a single bad entry stall a test. The probe now iterates
over the borrowed length plus the end marker and checks the marker.
The K API uses an explicit status and a u32 slot. A sum carrying
progress and a distinct end variant would express this directly.
See WORKAROUNDS item 14 for the payload limitation.

### Path verification

The first route expansion combined argument insertion, table validation,
inference requests and segment emission in one function. On 2f0700f0,
laser check printed zero diagnostics and laser verify --lean reported
`routes.function 186 failed Lean cutpoint check`. The reported site
was the entire function. Separate the emission pass at ct_routes_finish.
An indication of the specific unproved edge would help localize this.

The final path split also separated declaration and library loops.
The declaration check reported LEAN_CUTPOINT_FAIL on redirects
and publication. Splitting out ct_routes_overlap and ct_routes_publish
resolved it. The four-group build now verifies on both targets.

### Reserved parameter name

A parameter written as `out: Slice[u8]` produced LSR0002, expected
parameter name, found `out`. I used `dst: Slice[u8]`. A diagnostic
naming the reserved word and its role would explain the correction.

### Static JSON output capacity

The first implementation wrote `out` for a local and grouped cursor
and scratch arguments under one `edit`. The first spelling is reserved
(LSR0002). In the second, the later argument was read-only (LSR0105,
LSR1003 and LSR0107). In data/json_keys.lsrk, removing the second
`edit` on the cursor in ct_data_key and running `data/check.sh build`
reproduces the issue. The code now uses explicit `edit` per loan and
a local named `pos`. I wanted the parameter list to group the mode
as it groups the type. More importantly, a checked append returning
a space request would eliminate manual sentinel propagation. See
the proposed experiment in data/research.md. Neither blocks the port.

## Group integration

The lead is working through the following groups in dependency
order under the updated lane instructions. Counts include only the remaining
files. See each coverage table for progress.

| Pending group | Files | Rust lines | Needed from the writer |
|---|---:|---:|---|
| driver | 1 | 1,497 | Finish inference, declaration stores and checked file publication |

The driver still needs general syntax expansion and hygiene.
The joined provider experiment now borrows route tables and reads
Plan signatures. Syntax now supplies the argument renderer and
spelling comparisons. Plan searches the checked-in standard-name
roster. The record and frame helpers share a field index.
See [NEEDS.md](NEEDS.md) for the requests to the owning crates and
[SEAMS.tsv](SEAMS.tsv) for overlapping file counts.

## Adoption

On compiler update 3 all ten [lead workloads](oracle/bench-update3.txt)
regressed. The [joined checker](oracle/bench-joined.txt) took 54.33%
longer, with a paired 95% interval of +52.59% to +56.40%. Requested
bytes rose from 166,300 to 241,736 per check. Keep Rust. See research.md
for controls and limitations. The lane brief excludes reviewers.
The coordinator owns rung 4.

### Collection binder traversal

I wanted to scan sections, binder rows and result rows in one loop
nest and return the first refusal. With compiler 2f0700f0 the nested
version passed all native arms then failed the wasm32 Lean cutpoint
check. To reproduce, inline ct_collections_find and ct_collections_section
at their only calls in collections/bindings.lsrk, preserving the early
returns on errors and the outer continue on no match. Run
`collections/check.sh build`. Separating lookup left two failed
cutpoints. Separating the section scan too passed on both targets.
A loop invariant on each range that survives an inner early return
would avoid having to pass all of the same loans through two helpers.

### Wasm nested test frames

On 2f0700f0 build the collections tests with 4,096 words each for
p and h in oracle/check.py cases(), leaving the 2,048-byte output
in the outer test. Replay the Wasm build with the parent wasm.js.
The registration helper's frame and its caller together trapped at
test 1428. I wanted a compile-time bound across nonrecursive call
chains. I now size the private fixture arrays from the observed
maximum for each operation. The public API uses explicit resizable
loans. The production Wasm entry passed the original inputs directly.

### Calls and the name search

In `calls/names.lsrk`, inline the two loops of `ct_ca_scan`
in `ct_ca_find` using `CT_STANDARD_NAMES.len` and
`CT_CA_STATUS.len` as the respective loop ends. With the two
scope loops still in place, the 9d7587d8 native verifier reported
`calls.function 85 failed Lean cutpoint check` for the search and
86 for the caller. Passing the tables to a shared scan and using
`table.len` works. A diagnostic naming the affected loop would
help preserve direct iteration over the constant tables.

### Borrowing fixed labels and a shorter workspace

A helper `fn role(r: u32) -> Slice[u8]` returning `b"a state"`
or `b"a local"` failed LSR1002 even for static literals. I return
an offset and length in `calls/locals.lsrk`. A return annotation for
a static slice would make the labels easier to audit. Passing
`h.as_mut_slice().take(4)` as `edit h:` lost mutability with
LSR0105 and left later alias conflicts in the test. The probe now
uses its own four-word array. A mutable prefix operation would let
it share the original one.

### Projected names and temporary views

The property matcher needed a slice whose bytes come only from
`a`, with offsets in `p`. The compiler reported LSR1002 for
`fn ct_pa_name(p: Slice[u32],a: Slice[u8],at: u32) -> Slice[u8]`
with “without exactly one project root parameter”. Returning
`a.tail(p[at]).take(p[at+1])` is easy to inline. A diagnostic with
the exact position of the projection annotation and a suggested
parameter would make this straightforward to share.

### Component diagnostic suffix (resolved)

A conditional action hint used `var remedy=b""` followed by
`if computed: remedy=b"; write one action"`. LSR1013 forbids
rebinding the slice. I used `let hint=b"; write one action"` and
a mutable length, then `let remedy=hint.take(count)`. A conditional
expression selecting two static text slices could retain the
same lifetime without a second variable.

### Capture loops (resolved)

The first late-parameter scan combined parameter rejection, a nested
search for an earlier name and a selector write. Lean reported
`ct_cp_share` and `ct_components_captures` as failed cutpoints. Splitting
selection of complete types off the front was insufficient. See the
separate `ct_cp_silent`, `ct_cp_said` and `ct_cp_handoff` in
`components/captures.lsrk` for the passing version. I wanted to keep
the nested traversal together and see the first failed loop invariant.

### Concurrent Cargo publication

Two overlapping checks in this lane used the same release target.
After the group gates passed, the root check once failed the
unique existing archive assertion for `libexact_num.rlib`. To
exercise the race, run two copies of `./check.sh harvest` in
`components` with the same `CARGO_TARGET_DIR`. The Cargo command
succeeded in isolation. The root runner now holds an advisory lock
from the start of the release build through copying the six selected
archives to the invocation directory. The original cause remains
unconfirmed. No K source or verification rule changed.

### Bit packing for refinement facts

The expression `param==p[6]>>1` produced LSR0010 on both targets.
The accepted spelling is `param==(p[6]>>1)`. I would keep the
explicit grouping and include the two competing subexpressions
in the diagnostic. Negative and positive zero compare equal as
numbers. Interval equality compares their bits. The local minimum
and maximum implement the signed-zero tie rules explicitly.

### Mutable windows and local format choices

`edit dst: dst.as_mut_slice().take(3)` yielded LSR0105 and
LSR1003. The short and exact capacity tests now use different
arrays. An explicit checked `take_mut` would state the intended
loan. Assigning one of four constant byte strings to `var label`
hit LSR1013. The formatter now passes the literal in each branch
and saves the returned length. A branch expression producing a
single immutable slice would avoid repeating the format call.

`var out: FixedArray[u8,8]=fixed_new()` produced LSR0002. The
test now uses `buffer`. A diagnostic that names `out` as reserved
would distinguish this from a missing binding name.

### Visit order with dynamic counts

Adding `for kind in 1..<last` and a nested `for j in 0..<p[kind]`
to the phase switch made both native and Wasm report
`ct_holes_plan (function 55) ... Lean cutpoint check failed`.
In `holes/plan.lsrk` the same visit schedule proves after factoring
out `ct_ho_walk` and assigning `let count=p[kind]` before that
inner loop. I want to write the direct bound and see which loop and
value need a witness when the compiler cannot prove it.

### Projected mutable tails on the frame reader

A scratch consumer tried to return metadata and the typed rows in
a single word loan. `ct_type_decode(data: text, start: at+4, length:
count, edit rows: rows.tail(4))` produced `LSR0105`, expected
`MutSlice[u32]`, found `Slice[u32]`, followed by an aliasing
diagnostic. I want a mutable suffix whose borrow ends on return.
For now the host can lend metadata and output separately. No
compiler change is required for the surface reader.

A public `accept: fn(u32) -> bool` argument to `ct_style_attr`
in the catalog gave LSR0105. The language currently requires a
private function and a concrete wrapper for a known K predicate.
That works for lower's three style kinds. A file with a custom host
callback would need a known replacement. I would like an imported
generic operation specialized at the caller's known function, with
the same effect and lifetime checks as a direct call.

### Same name in a flat build

The original `shared.lsrk` descriptor has two fields named `params`
and `result`. A directory lookup in `signatures.lsrk` returns seven
fields. Both modules publish `CtSignature`. The standalone import
works, but flattening put them in the same namespace. The assembler
now qualifies the reader's row only when flattening. I would like
module-qualified imports in a joined build, checked against each
defining record so the two layouts cannot be confused.

### Update 7 adoption result

The [joined measurements](oracle/bench-joined-update7.txt) for
actions and typed holes both regress relative to the optimized
shipping checker. See [research.md](research.md) for paired
intervals and memory costs. These gaps block adoption. They do
not block further experiments on the driver.

### Checked publication and lexical projections

The live checker can now publish a checked lease. General inference
and expansion are still mixed. The local adapter borrows Rust
syntax and checker types, and the caller must supply contextual
bindings for callback operands. The pending upstream operations
are in [NEEDS.md](NEEDS.md). These limits keep `lib.rs` partial.

A parameter named `out` gave `LSR0002 expected parameter name`.
The advice writer uses `answer`. Its five fields still travel
through a word slice. A borrowed record result with the same
length and generation checks would remove those positional reads.

### Driver declaration and value checks

A test cursor spelled `22u64<<32` got `K line 17: a number cannot
touch a name`. The test now writes `as_u64(22)<<32`. A type-directed
literal in a shift would make the width clearer. This is authoring
friction only. The adapter projects the declaration cursor into the
existing service calls. The [input list](NEEDS.md) tracks the remaining syntax operations.
Rust materializers still hold recursive Ty objects and the checked
syntax lifetime.

### Checker inputs from aa4e82d684

The source `component App:\n  view:\n    Unknown()\n` returns one
ordered refusal and an empty root body in Rust. K returns status 4
without sealing a root. A stateful child also returns 4 even when
Rust can lift it and emits no error. Reproduce both with
`./check.sh expansion` and [these sources](oracle/expansion.rs).
A full checker needs partial expansion with diagnostics, lifting,
substitution, slot and control children, same-component calls and
hygiene. The adapter retains Rust for that traversal.

The first K fixture needed explicit imports for `CsOwnerView` and
the other records named in imported signatures (`LSR0203`). It now
imports the full list in both files. I would like the compiler to
identify the transitive layout once and allow the import of just
the names written by the caller.

A single function that normalized the file and traversed both
output lists failed the Lean cutpoint check. Extracting
`ct_check_root` kept the same assertions and passed. Increasing
normalization space for repeated calls then produced `stack frame
size (76256) exceeds limit (65536)` on Wasm. Splitting the frame
alone still trapped with `memory access out of bounds`. The Wasm
test now receives 4,096 u64 words through an exclusive slice from
the host. I would like a compile-time stack budget for a chain of
direct calls, including the target ABI and a largest-frame trace.

### Recording branches

The service overlay initially reported `error: missing documentation
for a function` on `infer_recording_ternaries`. A doc comment before
the include did not document the item inside the included file.
Moving it onto that item fixed the build. The rejection and retry
are part of the provider experiment. The K stack now owns the
traversal and memo decisions. Rust still owns the pointer map and
recursive materialization. The [measurements](oracle/bench-branches-update7.txt)
show a regression for both the section and the integrated workloads.

### Earlier status before the checked expansion refresh

All 12 independent group checks and the lead check passed. The
later provider comparisons passed separately. The final open file
is `contract/types/src/lib.rs`. The syntax owner still lists
`types_expansion` as partial at aa4e82d684. See the reproduction
above for the unpublished view. Rust still supplies full expansion,
the checked syntax lifetime, scope and recursive type objects,
parts of expression inference and the public ternary pointer map.
Keep the Rust implementation. Integrated performance regressed
and no independent reviews ran under this lane's brief.

### Driver frame index conversion on a 64-bit host (resolved)

In the disposable type checker, append a name to an invalid frame
after pushing a single empty frame. [The probe](driver/oracle/frame_index.rs)
runs inside the crate because the method is crate-visible.

```rust
let mut scope = Scope::default();
scope.push(vec![]);
scope.push_name_at(1usize << 32, ("late".into(), Ref::Slot(7), Ty::String));
```

At 9dfb3af0f6 the Rust reference panicked with
`index out of bounds: the len is 1 but the index is 4294967296`.
The adapter passed `at as u32`, added a name in frame zero and
returned `Some((Slot(7), String))` on lookup. At one the adapter
panicked with `invalid frame` instead of the original bounds text.
Run `./driver/check.sh skip` to compare those calls directly.

The adapter now reserves the largest u32 for an unrepresentable
index. K already rejects any index at or above the frame count.
The Rust projection keeps the wide index for the panic, before
modifying or detaching a frame. This fixes invalid host indices.
It does not establish support for storing more than a u32 count
of frames or passing a larger-than-u32 loan. The driver stays
partial. The remaining stateful child failure below is reproducible with
`./check.sh expansion`.

### Checked expansion at 9103dc16d5

**Historical probe.** The provider at 2eb275736a now lifts state
and handles option binder hygiene. Keep this reproducer with its
original pin. The file-wide action failure below remains current.

The unknown and recursive component examples at aa4e82d684 now
recover. Run `./check.sh expansion`. In this case the result has
a surviving text node and two refusals in line order, with the
same messages and source spans as Rust.

```
component App:
  view:
    Unknown()
    text "keep"
    App()
```

An invalid use inside a child called twice produces one refusal
at its authored span. The source comment in the syntax export
guide suggests one per visit. The actual provider and Rust agree
on one per distinct site in this example.

The following input still produces an unpublished status 4.
Rust verification expansion returns two instances, one root
node and no error. K cannot publish the lifted state. This is a
difference recorded in the test, so `lib.rs` remains partial.

```
component App:
  view:
    Child()
component Child:
  state n = 0
  view:
    text n
```

The checker's file-wide action pass is also missing. In Rust
`contract/types/src/lib.rs` calls `inline::calls::expand_file`
before `vnext::check_children`. In the current K provider,
`cs_expand_actions` rejects an unsealed draft with status 3 and
operates on `view.root` after publication. It cannot replace the
prepass on all components. This ordering matters for actions in
a child that calls another action. Nested local calls, lifted
actions, slots, injected declarations and hygiene under local
binders remain outside the published input. Rust still supplies
that pass and the final hygienic expansion in the Cargo run.


### Remaining adoption limits on December 16

The full run passed on 3214567e and integration 31a620780c still
marks `types_expansion` partial. Reproduce the stateful child above
with `./check.sh expansion`. Rust retains the prepass and hygienic
expansion, the syntax lifetime, recursive type and scope objects,
parts of expression inference and the ternary pointer map.
The [current measurements](oracle/bench-driver-audit.txt) reproduce
the performance gap with `./check.sh bench-joined` and
`./check.sh bench-expansion`. The action workload took 400.91%
longer in the joined checker and plain expansion took 300.81%
longer. Independent review remains open under the lane brief.

### File-wide action cycle in an unused child

Run `python3 -B oracle/action_cycle.py` from the crate directory
after sourcing the lane environment. This standalone reproducer
exits zero when it observes the gap. It adds no passing case to
the port totals.

```
component App:
  view:
    text "ok"
component Child:
  state n = 0
  action again:
    again()
  view:
    text n
```

Replace `again()` on line 7 with `n = 1` for the control.
[The Rust probe](oracle/action_cycle.rs) checks both forms with
`inline::calls::expand_file` and `contract_types::check`. Both
accept the control. Both refuse the cycle with `syntax-call-cycle`
at source 47, line 7, column 5. App never instantiates Child.

[The K probe](oracle/action_cycle.py) reads those same source bytes.
It verifies that the second declaration has an action and the draft
is live. At 2eb275736a `cs_expand_action_roots` returns 3 on both
drafts. After `cs_expand_checked_tables` publishes one instance,
`cs_expand_action_roots` returns 0 and there are no diagnostics. Native
O3, ASan/UBSan, Pilot and Wasm agree. This explains why applying
the action pass only to the published root would lose a refusal.
The joined Cargo checker still uses Rust for the file-wide pass.
