# Tree port

## Friction

The shared records contain nested fields, bool and f32. For example
`pub record Style:\n\tvisible: bool` cannot be the shared provider for
both targets on dc92ac9b. Use the fixed translation unit from PLAN.md.
I want to import shared nominal types and pass them between modules.
For collections of these records I wrote explicit scalar storage codecs.
An editable fixed array view is `edit walk: a.as_mut_slice()`. Using
`edit walk: a.as_slice()` gives `[LSR0105] argument `walk` of
`la_tree_fixture_child`: expected `MutSlice[u32]`, found `Slice[u32]``.
The edit marker could select the right view without repeating mutability.

## Wasm by-value style edit

From style.rs computed overflow, with the shared LaBoxStyle, this form
caused the freestanding build to fail on dc92ac9b.

```
fn la_tree_computed(s: LaBoxStyle) -> LaBoxStyle:
	var v=s
	var pair=s.overflow
	if pair.first==0 and la_forward_scrollable(pair.second): pair.first=4
	if pair.second==0 and la_forward_scrollable(pair.first): pair.second=4
	v.overflow=pair
	return v
```

```
wasm32 clang failed (exit status: 1):
wasm-ld-18: error: $SCRATCH/target/layout-tree/--4a8a16.o: undefined symbol: memmove
clang: error: linker command failed with exit code 1 (use -v to see invocation)
```

Clang emitted a 420-byte memmove in laser_la_tree_computed. The
freestanding runtime needs memmove. Returning just the pair and assigning
it into the caller's local style fixed the build.

## Borrowed fields and nested imports

The public Rust layout/api/src/style.rs NodeInfo and LayoutTree projections
contain borrowed children, styles and dependencies. SimpleTree returns
these through references that the job and transaction keep alive. The same
ABI issue affects saved NodeFieldsSnapshot and RemovedNode in style/undo.rs.
On 378c10b8, running `laser check loan.lsrk` on this file gives

```
record Loan:
	words: Slice[u64]

fn size(b: Loan) -> u32:
	return b.words.len
```

```
check loan.lsrk: FAILED (0.21 ms, 1 diags, 0/0 checks deleted)
  [LSR1001] Error line 1:1 (0..12): record `Loan` field `words` stores a second-class view type (violates Law 1/2)
    hint: Store a value `Span` cursor or `Handle[T]` instead of a view.
```

The following provider fields.lsrk and consumer consumer.lsrk reproduce
the import failure with `laser check consumer.lsrk`.

```
pub record Style:
	visible: bool
```

```
from "fields.lsrk" import Style

fn probe(s: Style) -> bool:
	return s.visible
```

```
consumer.lsrk: K line 1: $SCRATCH/repros/fields.lsrk: K line 2: public record fields require a fixed-width integer
```

I would like generated bindings for typed aggregate loans with an
explicit lifetime and imports for nested shared values on both targets.
The implementation joins sources and passes session-relative handles
and spans. The integration harness keeps Rust allocations alive and lends
slots. Full replacement of the Rust owner and its private mutation and
undo bodies requires a common handle-based job, transaction and leaf
adapter. That adapter is outside the tree writer's scope. The K-only
edit and rollback path operates on its own storage without Rust calls.

## Dynamic service lifetimes

The children.rs RawOps function pointers, style.rs Compare and the
state.rs leaf pointer and nested Debug values expose callback and
object-lifetime boundaries. On 378c10b8, `laser check callback.lsrk`
rejects even a single function parameter.

```
fn apply(f: fn(u32) -> u32, n: u32) -> u32:
	return f(n)
```

```
callback.lsrk: K line 1: [LSR0005] expected type; found `fn`
```

Desired support is a typed service table with borrowed receivers and a
host identity token stable across suspension. The child walk issues
requests instead, and lengths now handles comparison programs directly
in K. For state.rs the open Debug trait is a borrowed service.
K formats the optional leaf pointer from the supplied scalar address.
K also formats every label, key, list and numeric field. The host writes
the requested nested Debug values to the caller's String. The separate
packed dump uses IDs. It is not the Debug writer.

## Friction observed during integration

The desired record syntax and the K storage workaround are above.
An editable byte buffer named `edit out: Slice[u8]` gave
`[LSR0002] expected parameter name; found `out``.
I used `edit dst: Slice[u8]` and would prefer a reserved-word diagnostic.
The first attempt at shared expression storage required explicit
low/high u32 conversion. The lengths group's seven-word descriptor
now provides a single reader and writer. The tree keeps a compact
projection for frequently read dependencies.

## Remaining integration work by file

The line counts below measure functions that still have their original
body in the tested Rust overlay. They include signatures and internal
comments, exclude declarations without bodies and count a forwarding
function even when it calls K. For each function, compare its source
from the signature through its closing brace against the scratch copy.
These conservative counts describe the remaining Rust surface. Coverage
continues to count each file once.

### style.rs

The missing capability is a job-owned lifetime for the borrowed views
of a writable K slot. Of 1,429 lines, 562 (39.3%) are in unchanged
functions. These include the high-level insert, style assignment,
text style assignment and parts of dependency computation. The
concrete Rust trait still returns references to nested BoxStyle, slices
of NodeKey and Rc values. The session that supplies those references
must use the same tree for job effects, leaf changes and retirement.
Separate owner tables would invalidate saved projections on slot reuse.

The direct stored view in [repro/style.lsrk](repro/style.lsrk) gives
this output with `laser check repro/style.lsrk`.

```
[LSR1001] Error line 2:1 (68..84): record `TreeView` field `indices` stores a second-class view type (violates Law 1/2)
```

The K tree uses offsets and generations. The adapter now passes a row
per call for dependency changes, text, limits and age checks. K also
checks ancestor cycles and destination indices before reparenting.
On removal K checks whether the generation can be reused. Materializing Rust references after a yield still
requires the live job provider described in NOTES.md.

### style/undo.rs

The missing capability is transfer of a held payload between a live
job and its rollback journal through commit, rollback or retirement.
Of 998 lines, 572 (57.3%) are in unchanged functions. These include
shared style insertion and change classification, snapshot capture,
style hints and final restoration. The Rust transaction carries
the actual Rc payloads and private leaf-table saves. Only that provider
can consume or release its holds. This is the same open-session issue
described in txn/NOTES.md. A restored key alone cannot recover the
former allocation or the source registered with a solver.

The direct callback in [repro/undo.lsrk](repro/undo.lsrk) gives this
output with `laser check repro/undo.lsrk`.

```
repro/undo.lsrk: K line 3: [LSR0005] expected type; found `fn`
```

The K journal uses held indices and tagged requests. The projection
now asks K for the order of ancestor updates, the reparent phase, the
batch limits and field restore requests. The live job needs to service
the same saved IDs for its original writes and the final discard. The
K-only suspended-scan and measured-slot fixtures exercise this contract
without the stock job.

Both probes show why the direct representation fails. Neither compiler
diagnostic by itself prevents a port using the request protocol. The
outstanding service spans the jobs, leaf and txn writers. This lane's
assignment permits changes only inside tree.

## Compiler 2f0700f0

The three small probes still fail on this pin. The loan, callback and
import checks exit with codes 1, 2 and 2 respectively and the same
diagnostics as on 378c10b8. New support for cross-file calls does
not extend the public record form to the boolean field in this probe.

## Audit follow-up on 91ed8193

The packed standalone session still lends one u32-indexed array of
56-word rows. The new row check prevents overflow, and insert refuses
a full loan before writing the row. The integrated order path uses
sibling ordinals independently of the size and sparsity of that array.
The algorithm needs only a projection of the current list. It no
longer allocates a packed row for every unrelated slot.

### style/state.rs

The K cursor controls the slot sequence, field order and scalar text.
The adapter still calls Rust Debug for six values in oracle/adapter/state.rs.
Those are the dependency record, keyword counts, refusal, text string,
box style and text style. The output must match the pinned Rust Debug
implementations byte for byte, including escapes and nested fields.
The K session has compact contributions and handles for those values,
so a complete writer also needs access to the full nested fields and
the formatter for every type reached through them. The 35-line file
stays partial. The stable pointer vectors in oracle/tree.rs and the
public trace in oracle/adapter/calls.rs check the current division.

### Update 5 probe results

On 91ed8193 the stored slice, callback and imported boolean record
still fail with exit codes 1, 2 and 2. The stored view now also emits
LSR0105 at line 7, followed by LSR1001 at line 2. The import diagnostic
now permits f32 and f64 alongside fixed-width integers. The boolean
probe still fails with the diagnostic below.

```
consumer.lsrk: K line 1: $SCRATCH/repros/fields.lsrk: K line 2: public record fields require a fixed-width integer, f32 or f64
```

## Update 7 on 3214567e

The boolean import probe above now passes. So does a scalar callback with
a concrete named callee. Without that caller the compiler reports LSR0105
and asks for a concrete call. Both are used by the shared tree services.
The exact stored child projection in repro/style.lsrk still fails check
with LSR0105 on line 7 and LSR1001 on line 2. The void finalizer in
repro/undo.lsrk still fails on line 3 with "an operation must return a
fixed-width scalar". The named callbacks in shared/leaves.lsrk return
bool and work. A dynamic host MeasureLeaf object still has to outlive
the slot, the undo record and any outstanding measurement.

### Session integration

The regular group build stages the three shared K source modules in
scratch. The compiler refused symlinks for sibling modules and a hard
link across mounts failed with EXDEV. A module search path or a declared
package import would let the build resolve the existing sources directly.
The aggregate builder currently accepts only files below each group's
root and checks for unresolved calls before resolving sibling imports.
It uses portable.lsrk with the original local slot and field operations.
The group's linked job and direct tests use the published modules.
The parent has moved to the same 3214567e pin. The previous failure
at "update the recorded compiler pin" with 335a4d45 is historical.

### Remaining typed data

K owns the slot and free-list edits, the three retained block IDs and
the undo depth for measured leaf sources. The stock job still needs
typed Rust views for all borrowed values. Its leaner K projection does
not include full calc, grid and nested style objects. LaStyleHold has a
u32 length. A larger StoredText needs a paged block representation. The
raw cursor and text scan now keep u64 lengths and offsets. The stock
adapter keeps the full typed value for restoration. The transaction's
flat log omits the original tree and turn of its style ticket and keeps
a bit for an absent source. NOTES.md specifies the shared changes.

The debug writer now needs Rust Debug only for the two style objects.
The full nested values and matching float formatters are missing. K
writes the dependency and keyword records, all locally produced
refusals and escaped UTF-8. These changes supersede the Update 5
description of six host formatters.


## Published field and removed-row follow-up

The group imports shared/fields.lsrk and uses the published field
and removal operations. The linked adapter no longer keeps a second
TreeNode or an epoch and ordinal stack. K takes the row and holds the
rewind entries in a single loan. Rust still carries a typed child vector,
refusal bitmap, anonymous style cache and borrowed style and source views.
The job converts a refusal handle back to its original typed variant.
A linked removal needs 68 + 5*n u64 words, including lazy child keys.
The u32 span needs paging for more than floor((2^32-1-68)/5) children.
The tighter directory bound above applies first.

AncestorUndo remains open. Rust still combines the returned old and
new contributions into the stock walks and selects the kind of shared
style change using typed calc and grid values. See NOTES.md for the
requested record fields and journal changes.

The parent seam test reads the two reference loops by name from
tree/undo.lsrk. Moving those loops to portable.lsrk caused a failure
at oracle/seams.py:143 with `ValueError: not enough values to unpack
(expected 1, got 0)`. The reference loops now remain in undo.lsrk.
The group uses journal.lsrk instead. In a unified module build the
transaction rewind needs to pass edit h: because la_removed_child
takes an editable heap loan for both directions.

## Friction on 3214567e with the shared owners

A fixed array of records can be passed intact. A dynamic prefix of
that same record slice yields LSR0107, unknown method take. The
calculation adapter uses la_calcs_encode on the 64-record array
and takes a prefix of its scalar output before la_calc_install.
A record prefix would let it call la_calcs_install directly.

```
record Item:
	code: u32
fn size(items: Slice[Item]) -> u32:
	return items.len
pub fn test_record_prefix() -> bool:
	var a: FixedArray[Item, 2]=fixed_new()
	return size(a.as_slice().take(1))==1
```

The shared journal still names saved.style after the txn node save
moved that hold into saved.fields.styles. The tree group assembles
the published declarations with the two current member paths. To
retain a journal arena across separate ABI calls the job needs an
owned K session. Each boxed field currently holds one serialized row.
The page API supplies each writable slot by absolute index, while
the field operations still need a projected header and a rebased key.
The live free-list head must be hidden in this one-row view. The
old absolute free link exceeded one and the shared slot validator
refused capture and child restoration in two Rust rollback tests.
Both pass with the projected free link cleared and the original link
preserved on return.

On integration base aa4e82d684 the parent join initially reported
`ValueError: unresolved joined calls ['la_tree_bind_removed', 'la_tree_take_removed']`.
Moving those operations into provider.lsrk fixed the missing names.
The remaining parent build error is the assertion at
`oracle/groups.py:121` that rejects `file=="fields.lsrk"`.
The generated preamble and published sibling claim the same name.
See NOTES.md for the requested change. The tree check stages only
the published sibling and keeps the preamble in the entry.

### Freestanding ancestor and node journal bindings

The generated C of the linked adapter now uses LaserArena. With
only -DLASER_FREESTANDING the generated header hides its definitions
and clang reports `owner.c:2504:97: error: unknown type name 'LaserArena'`.
The K Wasm build passed independently. Compiling the binding objects
with -DLASER_WASM_STORAGE as well made the same generated runtime
available to the Rust workspace. A generated ABI build recipe could
supply that flag whenever the entry uses an arena.

## Independent review of aa4e82d684

The raw and nested child cursor's absolute index and depth no longer
need a u32 span in the Rust integration. windows.lsrk works on just
the top frame. The compact grid peer can continue using the original
u32 slice for its bounded packed store. SimpleTree checks each slot
index at insertion, so a valid parent cannot have 2^32 distinct live
children. The original slot-count narrowing on retirement is gone.

The partial state formatter still calls la_tree_state_step with a
u32 slot count and increments a u32 slot index. A directory with
exactly 2^32 slots needs a wider state cursor for its final slot
and the following free list. This is separate from retirement and the
wide directory. No full-size allocation was tested. The Rust lazy
anonymous cache now takes its display and writing from K. The allocation,
typed default fields and other borrowed style views remain in Rust.
