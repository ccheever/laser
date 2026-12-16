# Core plan styles

## Friction

The standalone replay initially used four spaces in generated tests
joined to tab-indented K. Laser reported "K line 120: mixed indentation.
Use one tab or two spaces per level throughout the file". Generate tabs
for the whole module. I wanted independently valid fragments to retain
their own indentation across a join.

### Public callback parameters

The reduced case for StyleUnit::prepare, BoundStyle::publish and
ColumnLink on compiler update 7 is

```k
pub fn cp_styles_apply(callback:fn(u32)->u32, slot:u32) -> u32:
	return callback(slot)
```

```text
check callback.lsrk: FAILED (0.17 ms, 1 diags, 0/0 checks deleted)
  [LSR0105] Error line 1:1 (0..63): function parameters require a private function. Export a wrapper with a concrete target
```

I wanted to retain a dynamically selected callback with its typed
environment through publication. K uses integer loans and explicit
requests. Session must retain and release the matching product and
turn loans. In particular columns.rs:13 retains a leaked static Box
in Rust. The K column slot can switch identities, but cannot own or
retire that Box. A private specialization has no dynamic target.
The typed graph also needs original CoreFault payloads for refusals.

### Literal pins and integration

The unmodified plan test app_and_declared_fixture_plans panics at
tests/census.rs:344 with "census differs at line 1; inspect
EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger". The pin
reports 83 apps and 103 plans versus 81 and 101 in its ledger.
The first attempted dependent exact-core-link also failed on the pin

```text
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-link/examples/../tests/fixtures/products/branch.expr:1:1
error: could not compile `exact-core-link` (example "product_branch") due to 1 previous error
```

The alternate dependent is exact-core-cost. Keep both original
failures in the record. No reference ledger or test was edited.

## Ownership still crossing the group boundary

* computed.rs needs a retained declaration store shared by the product
  parser, paint, display and session. The lead has adopted BoundStyle
  request/answer/publish. The provider still owns parsed declarations,
  alternative evaluation and calls on Turn. The local adapter's binding
  offset is scoped to a single provider. It cannot authorize cross-site
  dispatch by itself.
* field.rs needs a writable Turn, Names and journal loan shared with
  settlement, plus the native description and dialog entry points.
  K selects effects. The group does not own the journal or core.
* columns.rs needs the static provider loan described above.
* state/root_font.rs needs the session's MountedState downcast, committed
  font handle, command view, journal and the evaluator's untyped display.
  The session's SEAMS.tsv still has open MountedState installation and
  selection and Session journal and command borrow views.
* state/splits.rs needs the open PaneStyleState saved styles seam and
  the evaluator's route projections. A pane update has to publish in
  the same core transaction as layout and remove any discarded handle.
* theme.rs needs plan, expression scan and recursive row loans. Projected
  fields are handled in K. The keyed traversal and installation remain
  in the provider, as does the product's ThemeLink table.
* translate.rs needs plan inspection, declaration, list, site and
  StyleIr lowering from the other owners. K owns wire output after those
  inputs have been supplied. The scratch serializer still requires a
  single u32-addressable pool.

The assignment fences leave the shared schema, session, evaluator and
core publication sites with their owners. The local projections and
requests are documented in styles/NOTES.md. Partial fixture coverage,
sampled mutations and missing per-entry original-answer bypass checks
also prevent a complete differential claim.
