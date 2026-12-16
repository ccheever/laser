# Lists

## Friction

* Rust passes ConstraintSpace between modules. Before update 6, K could not
  import this nested record or pass it in a cross-file function (see the
  lead's import probe in layout/api/oracle/imports.py). Update 6 admits
  nested public records of fixed-width fields. Many lists functions return
  records such as `LaChildIterItem` (with a `bool`) to callers in the same
  join, and I did not test a split. The joined source costs nothing
  measurable, so I kept it under update 6's rule against style-only
  rewrites.
* A replay of recorded ABI calls needs growable u64 memory that K functions
  can borrow as `Slice[u64]`. `Arena[u64]` has no `as_mut_slice` (only
  `Arena[u8]` does: `LSR0107 unknown Arena method as_mut_slice`), so the
  replay keeps six fixed 4,096-word slots and the tracer leaves out calls on
  larger memories. A borrowable growable scalar buffer would let the replay
  cover every call.
* The aliasing rule refuses `edit a:` together with a read of `a[...]` in
  another argument of the same call (LSR1003). Each such read is hoisted to
  a local first; the diagnostic could suggest the hoist.
* `if z&1==0:` is refused with LSR0010 (mixing precedence classes); the
  parentheses it asks for are fine, but the message does not name the two
  operators.
* The portable storage interface uses scalar slices alongside records since a
  slice cannot be a field and Arena has no wasm32 implementation. A portable
  growable buffer owned across calls would remove this transport code.

* The first full Wasm replay reported
  "error: wasm32 Lean certify gate failed (1194/2207 sites Lean-certified)".
  Verification named la_lists_interner_cases and la_lists_child_case.
  Pulling the nested op loop into la_lists_blob_case and passing the
  child input count as an argument left the latter failing at 1258/2211.
  Splitting the push loop into la_lists_fill fixed the check. I wanted
  the diagnostic to point directly to the failed loop in the K file.
* A field carrying &mut LayoutPoint across IndexMut cannot be represented
  by a K return. The K setter checks exclusivity and writes a copied point.
  The adapter lends a typed Rust projection and imports the mutation at the
  next access. A checked mutable subview of one stored element could avoid
  this projection. No change to Laser requested for this experiment.

## Small reproductions at dc92ac9b

The Rust `ConstraintSpace` carries optional widths. I wanted to import its
tagged fields by name and pass the record between files. With fields.lsrk

```
pub record OptionalWidth:
	present: bool
	value: i32
```

and app.lsrk

```
from "fields.lsrk" import OptionalWidth
pub fn width() -> i32:
	let w=OptionalWidth(present: true, value: 1)
	return w.value
```

`laser check app.lsrk` reported the following with the scratch prefix omitted.

```
app.lsrk: K line 1: fields.lsrk: K line 2: public record fields require a fixed-width integer
```

The join keeps the single shared declaration and record-valued calls.

Rust's `ChildIter<'a>` and `IndexMut<usize, Output = LayoutPoint>` borrow
from list storage. The smallest example of a stored loan is loan_record.lsrk.

```
record ChildView:
	children: Slice[u64]
fn count(view: ChildView) -> u32:
	return view.children.len
```

`laser check loan_record.lsrk` printed

```
check loan_record.lsrk: FAILED (0.21 ms, 1 diags, 0/0 checks deleted)
  [LSR1001] Error line 1:1 (0..17): record `ChildView` field `children` stores a second-class view type (violates Law 1/2)
    hint: Store a value `Span` cursor or `Handle[T]` instead of a view.
```

The replacement iterator holds `LaChildList` and an index. Each step takes
the current slice and returns an optional copied value. The checked write
takes a point value. Both examples are expected language limits. Neither
blocks the group.

## Revalidation on compiler 378c10b8

The shared declarations still require the single-source join. Neither
the new compiler nor this group changes the layout of a public record.
No open compiler blocker remains.

The first raw mutation run inverted the free-list continuation condition
`while next!=0 and next<p:` and the executable spun on the null link.
For the native mutation command a CPU limit now bounds each program.
The ordinary tests keep all three arms. A per-entry native execution
budget would simplify running intentionally broken programs.

On this host the Rust workspace emits LLVM 23 bitcode. Apple's LLVM 21
linker diagnosed `Unknown attribute kind (105)` when linking the oracle
directly. Supplying `-Cembed-bitcode=yes -Clto=thin` uses rustc's own
bitcode reader, matching the workspace release profile. This was a
driver problem outside K.

## Audit rerun on 2f0700f0

No compiler issue blocks the repair. The lead's fixed join still
supplies records shared with the other groups. Updating a nested
`changed.offset.x` field in a fixture reported
`[bridge] invalid assignment target`. Assigning a LaLayoutPoint to
`changed.offset` worked. Direct nested field updates would simplify it.
The first combined child boundary fixture reported
`test_la_lists_child_short_loans ... failed Lean cutpoint check`.
Separating the inline and prefix cases kept every assertion and made
the failing loop independently testable. An indication of the exact
loop and the unproved property would help.

## Compiler update 4 and release behavior

No compiler defect is blocking these changes. Rust uses debug assertions
for the writer contract and a physical four-entry buffer for inline
replacement. Release callers can therefore push on a borrowed list or
write a spare slot, including its retain and release side effects. These
are upstream behaviors reproduced for comparison. Callers should keep
using the writer contract and logical indices.

The stable Rust formatter exposes the two Debug hex modes through its
deprecated flags method. The adapter transports the bits from rustc
1.100.1. Recheck the flagged transcript on any toolchain change.
The new gate builds a separate panic=unwind comparison with the matching
Cargo profile. Linking it against ordinary release artifacts failed with
“the crate exact_layout requires panic strategy abort”.

## Earlier integration status at 74a884c05

The API root command stopped in oracle/run.py before any build with
`AssertionError: update the recorded compiler pin`. Its compiler-pin
then named 2f0700f0. The lead owns that file. The lists group checked
9d7587d8. I verified the current toolchain pin independently and ran
the combined builder and peer replay from the lead's Python modules.
Both targets and all three peer arms passed. The combined vendor
check also warns about text and tree snapshots in other groups.
The table used by lists matches snapshot 006.

## F9 and compiler update 5

The earlier pin mismatch is resolved at 513a16a27. The lead, the lists
gate and the live toolchain all name 91ed8193. The panic text difference
was in the adapter's assertion. No compiler change was necessary.
The borrowed word buffers still use the port's u32 offsets and keep
their high-water capacity. The audit did not exercise multi-gigabyte
loans. The capacity and count tests use synthetic boundary values.

The first check under the new parent failed in the standalone oracle
link with `failed to get bitcode from object file for LTO (Can't find
section __bitcode)`. The API helper now disables LTO only for rlibs
built for standalone rustc. I removed the explicit thin LTO request
from the three lists harnesses. Cargo still runs all original release
tests with the workspace profile.

## Round 4 on 3214567e

Nothing blocks the check. It passes under update 7, and Lean approvals
rose from 1,461 to 1,464 of 2,798 per target. Two limits shape it:

* The ABI replay keeps memories in six fixed 4,096-word slots, because no
  growable `u64` storage can be lent as `Slice[u64]` (Friction above).
  Calls on larger memories, mostly lane snapshots in the grid suite, are
  left out, and some lanes survivors stay open for that reason.
  Reproducer: `var x: Arena[u64]=arena_new(0)` then `f(edit a:
  x.as_mut_slice())` gives `LSR0107 unknown Arena method as_mut_slice`.
* The ABI passes one debug flag. Rust follows `debug_assertions` for its
  `debug_assert!` refusals and `overflow-checks` for arithmetic, and the
  adapter can read only the first (`cfg!(debug_assertions)`); stable Rust
  has no cfg for overflow checks. With the two settings set apart, K and
  Rust differ on Released::len and owner-count wraps. This is named in
  the child_list.rs row.
