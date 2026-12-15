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
in K. For state.rs, K emits the slot order, numeric fields and labels.
The adapter issues the nested Debug writes for each borrowed value and
obtains the Rc pointer. The independent K dump uses stable source IDs
and packed values. Reproducing the Rust pointer and derived Debug text
without those external formatting services remains open.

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

* style.rs needs a common owner for the job, transaction and leaf
  services. Rust currently lends slots to the read and order adapters.
  To replace the mutation bodies, route the job's edits into the K
  session and keep its loans alive until borrowed children, styles
  and text projections have expired. Keep a single source identity
  across yields. The session must retain leaf sources and retire them
  through the leaf service.
* style/undo.rs needs the same owner for both the original edit and
  its rollback. Returning a K snapshot to the stock transaction would
  leave the Rust transaction's saved Vec and Rc payloads out of sync.
  The K journal, a zero-credit yield, a one-credit restore and resumption
  of an interrupted scan run together in oracle/journal.lsrk. The
  separate measured-slot test passes the new leaf undo loan. Joining
  those paths to all live jobs requires the shared session driver
  described in txn/NOTES.md.
* style/state.rs needs access to the actual live source address and
  formatting for all nested values. For example, two allocations with
  the same leaf data print distinct addresses. A tree-relative handle
  cannot substitute for either address in a byte comparison. The
  adapter passes the selected values to Rust Debug and obtains each
  source address there. Independent K state comparisons use handles.

The compiler examples above explain the current representation. The
shared session can use explicit handles and request loops on this pin.
It still needs a single lifetime protocol across the group boundaries.

## Compiler 2f0700f0

The three small probes still fail on this pin. The loan, callback and
import checks exit with codes 1, 2 and 2 respectively and the same
diagnostics as on 378c10b8. New support for cross-file calls does
not extend the public record form to the boolean field in this probe.
