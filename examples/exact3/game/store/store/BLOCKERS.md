# Store group on 3214567e

Run `"$LASER" check repro/NAME.lsrk` independently on each file. Each row below has one principal missing capability. The counts are entire files held at partial, including K-backed operations, with the inventory count in parentheses.

| Rust path | Lines held at partial | Missing capability | Reproducer |
|---|---:|---|---|
| game/store/src/lib.rs | 904 (905) | Move a downstream generic Bundle member into a typed page | [bundle](repro/bundle.lsrk) |
| game/store/src/column.rs | 867 (868) | Keep a typed allocation pinned for the lifetime of an escaping row loan | [loan](repro/loan.lsrk) |

The [hook](repro/hook.lsrk) example isolates the additional dispatch limit shared by both files. Private named functions can select a fixed K body. Component implementations and destructors are supplied by downstream Rust crates.

## Typed guards and slot lifetime

```
record GsTypedGuard:
	rows: Slice[u32]
```

```
[LSR1001] Error line 1:1 (0..20): record `GsTypedGuard` field `rows` stores a second-class view type (violates Law 1/2)
    hint: Keep the storage separate. For a slice, store an offset and length as integers, then check them against the original storage when borrowing again.
```

game/store/src/column.rs Reading, row_as, mark, lend, retired pages and src/lib.rs get, get_mut and pages need references valid under a hold, including across a second page's detachment. A rechecked offset works for initialized byte storage. Rust callers can keep a reference and read it again without calling K. A movable byte arena also cannot represent aligned generic values with pointers or uninitialized padding. Keep the typed table and its pinned addresses at the native boundary. Need a typed retained loan or an opaque pinned allocation with a checked release.

## Heterogeneous bundles and component hooks

```
fn gs_bundle_insert[T](value: T) -> T:
	return value
```

```
bundle.lsrk: K line 1: use fn name(parameters) -> type:
```

```
pub fn gs_column_clone(index: u32, copy: fn(u32) -> bool) -> bool:
	return copy(index)
```

```
[LSR0105] Error line 1:1 (0..66): function parameters require a private function. Export a wrapper with a concrete target
```

Bundle::insert in src/lib.rs accepts downstream component types. Column::own, insert, remove, clear, settle and Drop in src/column.rs must execute their registered Clone and Drop, including reentry and unwinding. Private named operations cannot dispatch downstream Rust code. Need a typed move and host callback with unwind completion. K issues decisions and tracks poison across host calls. The host keeps tuple decomposition, actual moves, clone, destructors, source locations and raising Rust panics.

## Friction

The first standalone runner hit `ModuleNotFoundError: No module named 'adapter.integrate'; 'adapter' is not a package` since the group's adapter.py shadowed the root namespace package. The scratch runner uses the lead's import root. For K, I wanted a retained GsTypedGuard and generic gs_bundle_insert as above. I used the shared GsRowLoan and scalar presence and hold selection at the boundary instead.

The dense replay originally put the eight-word load and stamp comparison inside `for i in 0..<(data.len/156)`. Lean reported `slice.function 38 failed Lean cutpoint check` and `slice.function 43 failed Lean cutpoint check`. I wanted to keep one counted loop over pages with nested comparisons. I used `if not gs_check_dense_marks(data:, p:): return false` in that loop. The unchanged comparisons now verify.

Direct linking for the lending witness gave `fatal error: strict provenance is not compatible with calling native functions`. I wanted to call the generated K bindings in Miri with strict provenance. I used a synchronous scalar exchange for gs_lend_read, gs_allocator_matches, gs_column_prepare and gs_advance. The alias witness and its control run without exposing any interpreted addresses to native code.

The valid-input replays cannot observe a loosened `requires row<stamps.len`. I wanted a portable K assertion on a contract failure with unchanged output. I used host calls through the generated bindings, including one at revision overflow, and compared the precise error and both buffers. The Miri bridge also needed separate Cargo target directories to prevent a warm stock run from reusing adapted objects after restoring old timestamps.

I wanted to use `from "listed.lsrk" import gs_listed_register` directly from the schema owner. The native build reported `owner dependencies must contain only public records and imports`. The owner check resolves the named imports against the published listing module in scratch. GsBase is imported from the unchanged fields module. Registered schema offsets do not supply concrete type authority. See NOTES.md for the remaining required operations.

The merged portable library at compiler 3214567e has 484 approved and 169 residual sites per target. The pre-merge library had 487 and 169. These graphs have different functions. The new lead baseline without this lane's additions has 460 and 158. The group's standalone graph grew from 223 to 267 approved. No same-source loss was observed. Compare the lead's oracle/records.py graph with the prior one and see research.md before treating a change in the combined total as a compiler regression.

The history prototype tried `return gs_update(edit dst: stamps.as_mut_slice(), row:, value:)` with an owner field `stamps: Arena[u64]`. The native owner build returned `LSR0107 unknown Arena method as_mut_slice`. I wanted an exclusive temporary view of the owned word range. I used indexed arena reads and writes, fixed local arrays for the portable transitions and a copied word for the marks reader. The remaining pinned-memory problem concerns actual component references.
