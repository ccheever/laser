# Tabs

## Friction

The public interface carries dyn Any, callback loans and nested mutable
Sole hooks. See tabs/NOTES.md for the live provider operations needed.

Update 7 gives LSR1003 "cannot write to read-only slice parameter
`tops`" on `edit facts, tops: Slice[u32]`. The port now spells
`edit facts: Slice[u32], edit tops: Slice[u32]`. A shared edit mode
would parallel the grouped read parameters. The check also requires
named arguments for a boolean tuple, e.g. `tabbed: true, root: false`.
The diagnostic identified both fixes.

The declaration scan hit this error after separating the traversal helpers.

```
Lean certify gate failed on `tabs` (205 residual site(s)): cp_tabs_parent (function 16) failed Lean cutpoint check, cp_tabs_node (function 17) failed Lean cutpoint check, cp_tab_panels (function 20) failed Lean cutpoint check
```

The loops in tabs.rs panel_sites become `for i in 0..<p[k+3]:`
for bindings and `for i in 0..<(p[1]-p[0]):` for arm hops.
Giving those limits local names, also for the node count, passed
without changing the traversals. I wanted the inline upper bound
on these immutable tables. Use scan.lsrk and inline the three
named bounds to reproduce in the group build.

## Live window and retained-row loans

The pinned windows.rs lines 8–34 and 60–120 store a borrowed candidate
directory, a Windows reference and a Sole trait object. tabs.rs uses
Sole and Gate during a nested render and loans typed state during a
turn. These two reduced declarations fail under update 7.

```
record CpTabsLoan:
	rows: Slice[u32]

pub fn cp_tabs_len(rows: Slice[u32]) -> u32:
	let view=CpTabsLoan(rows:)
	return view.rows.len
```

```
check loan.lsrk: FAILED (0.26 ms, 2 diags, 0/0 checks deleted)
  [LSR0105] Error line 6:2 (112..132): unsupported K expression has no executable value
  [LSR1001] Error line 1:1 (0..18): record `CpTabsLoan` field `rows` stores a second-class view type (violates Law 1/2)
    hint: Keep the storage separate. For a slice, store an offset and length as integers, then check them against the original storage when borrowing again.

```

```
record CpTabsLink:
	select: fn(u32) -> u32

pub fn cp_tabs_select(id: u32) -> u32:
	return id
```

```
callback.lsrk: K line 2: expected one typed field per line
```

Scoped callbacks with borrowed contexts would express the Rust directly.
Current K can use requests, offsets and generation-checked loans instead.
The missing product interfaces are the live Rows and Instances.patch
loans, Scope read-set transfers and in-render Sole and window callbacks
listed by core-plan/rows/NOTES.md and core-plan/NEEDS.md. Neither a Rust
shadow store nor a second session writer would meet the ownership rule.
Use opaque synchronous source choices in windows.lsrk and return command
indices from mounted.lsrk until those providers can drive the requests.
The group never changes their implementations.

## Pinned reference

cargo test --offline --locked --no-fail-fast -p exact-core-plan -p
exact-engine-origin -- --test-threads=2 exits 101 in stock Rust.
`app_and_declared_fixture_plans` reports
`census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger`.
No exception or ledger edit applied.

Both runs emitted the same 83 apps, 103 plans and 16 fixtures. The
comparison of 637 outcomes and the census bytes passed. The upstream
failure remains in evidence.json and prevents rung 3.

## Test path

Two tests inspect Rust representation or allocation outside the projected
calls. `a_tab_fact_has_no_window_path_storage` needs the live typed fact
layout. `a_region_makes_nothing_of_a_row_with_no_unit` exercises the
external regions allocator. They remain Rust-only until those providers
participate. The other 22 tests supply partial projections.
