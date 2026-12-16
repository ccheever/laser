# Rows

## Friction

An edited fixed-array prefix written as `flags.as_mut_slice().take(n)`
gave LSR0105 (expected MutSlice[u8], found Slice[u8]) and LSR1003.
Used `flags.as_mut_slice().take_mut(n)` as in WORKAROUNDS 75. A prefix
operation that preserved the loan mode would make the intended edit clear.

### Mutable word scratch

```
pub fn f() -> u32:
	var a: Arena[u32]=arena_new(0)
	return a.as_mut_slice().len
```

The run sorting pass in rows/runs.rs needs two orders of the
same triples. Building the helper in owner mode with a.as_mut_slice()
on the word arena reported `native K build: LSR0107 unknown Arena
method \`as_mut_slice\``. Borrowing initialized u32s like bytes would
remove the second scratch loan. The caller now lends by_old.

Combining sort, coalescing and gap selection in one body reported
`store.cp_rows_structure_runs (function 11): Lean cutpoint check
failed. Function not proved.` Splitting the traversals gave an
ordinary Lean build with runtime checks. A line for the failing
loop would have located this faster.

## Upstream fixture and link requirements

Both cargo runs exit 101 with the same assertion at
engine/core-plan/tests/census.rs in app_and_declared_fixture_plans.

    census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger

Both outputs hash to 7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904.
The reference tree and tests stay pinned. The differential command accepts
matching outcomes only if both packages ran and census bytes match.
A passing comparison leaves the stock test failure visible.

The outstanding integration issue is a product interface. See the parent
NEEDS.md requests for typed arbitrary Plan values, mutable evaluation Scope,
mounted program/row handles and staged graph slots with rollback. The
session has no linked K provider for these yet. In rows.rs Program::render
needs a nested evaluation and collection loan. In remade.rs remake needs
that loan inside another turn. In install.rs staged_live consumes
Instances<Value> and must retire exactly the old mounted entries after
commit. In append.rs the provider owns projection::landing and its
mutable key ledger and calls through Forest and Scope. Local numeric
tokens cannot give a second owner authority to publish that state.
These are shared product dependencies, separate from the compiler issues.

### Additional friction

The large order replay on the new compiler identified the precise loop
as a failed cutpoint. Moving command replay to cp_rows_commands preserved
all assertions and passed Lean. A first link of a working scratch overlay
failed when new generated bindings and the archive were built at different
times. Freezing both for the duration of Cargo's run fixed the mismatch.
Neither problem remains a reason to block a source file.

## Update 7 follow-up

### rows.rs — 1,473 lines

The remaining capability is calling the mounted product renderer with
its live scope and writable instance graph. `repro/render.lsrk` reduces
KeptLinks.occurrence to one runtime-selected entry. On the Update 7
compiler, `$LASER check repro/render.lsrk` reports

    [LSR0105] Error line 2:1 (67..129): function parameters require a private function. Export a wrapper with a concrete target

A private named operation works when both bodies are in the same
module. Here the product supplies a borrowed program and hook. A
shared K dispatch implementation for those loans would also solve it.
CpKept now retains keys, items and their plan values. Graph and session
loans must expose the same plan store to remove the Rust allocation pins
for heap strings, lists, records and Some.

### rows/remade.rs — 471 lines

K now stores enclosing paths and pins them across a child turn. The Rust implementation re-enters template::within with
the live graph and a new scope. The reduced call in repro/frames.lsrk
fails with `$LASER check repro/frames.lsrk` on Update 7.

    [LSR0105] Error line 2:1 (68..122): recursive call through `__kfn_6_within_child`

The frame ids are available. Scope suspension and restoration still
need the provider's shared graph, context and lazy call handles. The
recursive call diagnostic concerns dispatch. Storage uses a K loop.

### rows/install.rs — 329 lines

Commit still needs a transferable loan for the staged Instances<Value>
graph. The host swaps it into the mounted graph and retires the old
entries. The adapter can plan the transfer with numeric indices, but
cannot publish or retire the provider's values from a K record.
`$LASER check repro/instances.lsrk` rejects even a byte loan.

    K line 3: public record fields require a fixed-width integer, float, bool or shared record

A graph owner offering commit/retire by shared handle would avoid
embedding the loan. The current install pins the old batch during
replacement and the parent during recursive installation.

### append.rs — 128 lines

The missing capability is a borrowed provider for a page landing.
The Book, mutable key ledger and Forest::appended hook must stay
valid across a call with the original dyn Scope. K decides each
request, including read subscription and key charge. Rust still
calls the linked provider and publishes the answer. A reduced
runtime table in `$LASER check repro/landing.lsrk` reports

    K line 3: expected one typed field per line

Private named functions work for static choices. A shared provider
handle with a lifetime covering the request and its reply would also
allow the caller to dispense with the runtime function field.

## Parent checks at aa4e82d684

The full joined build and coverage ledger failed outside the group.
The diagnostic locations and requested fixes are in NOTES.md.

    joined.lsrk: K line 24143: mixed indentation. Use one tab or two spaces per level throughout the file
    AssertionError: (PosixPath('clocks/coverage.csv'), PosixPath('clocks/session/live_store.lsrk'))

The first location is admission/direct.lsrk in the joined source.
The same body occurs at line 23495 of the owner projections.

## Width and storage observations

The width discrepancy was in our adapter and representation. All three
reported inputs now use the full logical width. The owner binding for
a single `Slice` still checks the physical element count against
`i32::MAX`. This is visible in the generated CpRowsPatch seal method.
No test allocates billions of rows or a multi-gigabyte key. The adapter
uses the exact requested reader buffer length and traversal queue size.
A new empty map still has the cost of a new Session. A shared session
that can serve independently created empty maps would reduce that cost.
