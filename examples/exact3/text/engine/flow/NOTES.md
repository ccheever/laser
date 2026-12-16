## Coverage accounting

The flow coverage rows count lines with
the parent inventory's split on newline. The brief and wc -l count
787 + 343 + 65 = 1,195 physical lines. The inventory includes the
terminal empty field in each file.

## Baseline plan

Use single-line normal collapse on clean borrowed input and on dirty
bidi, segment and space runs. Compare byte contents and Cow variant
before timing. Alternate the order of optimized Rust and K on identical
inputs. Record raw samples and allocation requests separately. Treat
shared-machine measurements as baselines only.

## First differential run

The engine suites pass on the initial adapter. Its local return audit
reported `RuntimeError: missing native K return: te_flow_styles_valid`.
The lead's integration also runs a supplemental probe. Flow now checks
this predicate on the original and linked APIs in its separate probe.
Mutation 18 of whitespace suppressed the malformed input return. Its
native process was stopped after 177 seconds without termination. The bounded replay used a 15-second native limit. A second non-advancing
mutation in store also needed a 45-second limit around the whole test
process. See REPORT.md for the separate counts.

## Linking the collector

The existing `groups.paragraph` hook builds both independent sessions.
The generated paragraph_k binding exposes the second as
`paragraph_k::store::host::Session`. Keep the store directory and
libstore.a beside the paragraph output until rustc has linked the
wrapper. No new parent flags are needed. Native symbol probes for
the standalone item splitting and UTF-16 map entry points remain in
the vector checks. The integrated caller reaches those operations
inside the native owner and no longer uses the four separate FFI calls.

## For the lead

The dense source columns need one relaxation if they are to accept all
Flow rows. In shared/columns.lsrk, remove `or source_end<source_start`
from te_column_push and `if start>end: return false` from
te_column_change for independently mapped source endpoints. Keep the
strict byte constraints. A space at source 100..101 followed by one
at 2..3 collapses to 100..3. The local seal helper appends that exact
TeCellColumn directly for reversed endpoints. The shared file is
unchanged. The same issue can occur for authored, reversed source
ranges in shared/item_rows.lsrk. The local collector checks the tag and
atomic ID before retaining those endpoints.

## Typed release

The shared retirement FIFO now runs under TeItemsOwner. The sole Rust
projection is contiguous. FragmentArena drives a deferred iterator
that borrows the next ID and length, consumes exactly that many
projected rows and acknowledges the page. After the last page, layout
polls once more. No change to the lead's generic Parts adapter is needed.

### Items after adopting the published types

The shared slot functions now decode the public cell predicates.
TeItemsOwner.descriptor reads the shared TeItem and resolves an atomic
through te_item_atomic. Page positions come from the owner. The five
published modules supply storage and transitions but three operations
are still missing for items.rs.

* Provide a read-only UTF-8 loan and an ordered typed Item loan lasting
  until the next mutable access to Items. An ID or a copied seven-word
  projection cannot supply the existing Rust references.
* Please expose lossless access to AuthoredPercentage's two coefficient
  words and exponent in layout. The item owner now holds node identity,
  direction, paint, continuation, signed edges and alignment by checked
  payload ID. The exceptional authored decimal remains opaque. The
  public fraction() conversion loses precision. A shared record for
  this value would let us drop the temporary Rust loan.
* Supply a layout paragraph handle that retains its data while a Flow
  is borrowed, plus a way to keep public cell and edge edits in sync
  with the sealed K columns. Direct edits can currently bypass any K
  owner. A slot supplies a copy and has no write-back or invalidation
  operation on the public vectors.

Keep the earlier source-endpoint relaxation for both source files.

### Whitespace after adopting the published types

The integrated call now passes one descriptor from TeItemsOwner to
TeFlowOwner. It no longer reconstructs cell tags or retains a second
list of item references through the suspension. te_schedule,
te_charge_poll and te_resume_poll own the pending transition. Only the
Rust executor can suspend the caller. The last hold on the concrete
ShapeParagraph, the returned Rust Cow storage and the public vectors
still have to survive beyond the native session. The lead needs an
immutable, retainable paragraph handle with an owned UTF-8 transfer
and a release callback from the layout arena. The returned Flow also
needs the cell loan and invalidation behavior described above.

TeFlowOwner.request now chooses every input and finish transition.
TeFlowOwner.window accepts scalar-aligned loans and uses u64 cursors
for normal collapse. TeItemsOwner keeps exceptional source positions
and styles in TeFlowWide. Please publish segmented item bytes and
paragraph output with checked u64 positions for giant paragraphs.
The current item and column records only store u32 endpoints.

### Joint native audit

The lead's te_witness_native exercises the cell glyphless test but
misses ItemKind::glyphless_interval. The unchanged suites do not invoke
that public method. To include it in the aggregate runtime audit, add
`values.push(crate::items::ItemKind::Tab.glyphless_interval() as u32);`
to oracle/call_probe.rs before the TE_NATIVE print. This group runs
its existing stock-versus-integrated te_record_flow probe as well as
the lead's probe in check.sh join. Both keep all original tests intact.

### Combined inventory and audit replay

The lead inventory counts the terminal empty field. The bidi ledger
uses physical lines for its three files. The flow join verifies those
lengths against Rust and converts the three counts only in a scratch
copy for the lead checker. A single convention in groups.inventory
and all ledgers would remove that extra step.

The linked flow challenge changes the dirty fill after the native
status check. The supplemental test must then see the altered byte.
One successful return from the probe alone cannot demonstrate this
dependency. The paired supplemental probe also exercises the thirteen
audit inputs, including the two Items clones.

The current combined suites also miss te_lb_unpack, te_break_push
and te_break_allows. The new oracle/break_probe.rs drives the
private token stream and break state on each side after the normal
suites. The lead can use the same paired probe for the core audit.
