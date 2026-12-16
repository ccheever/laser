# exact-core-plan ownership and integration

Exact3 fa6a2bcc. [GROUPS.tsv](GROUPS.tsv) assigns all 115 paths once, in
dependency order. The lead writes the root files, vendor snapshots,
`shared/` and `session/`. The index writer inherits the existing K owner. Every other group has one writer, confined to its named directory,
including its own oracle, check, evidence, coverage and research. A method
belongs to the file defining it, including extensions of Session. Submit
coverage by original path. The lead merges rows and checks counts. A type
declaration alone earns no coverage. Rust test groups own replay and
integration fixtures, never alternate production bodies.

## Frozen interface

[types.lsrk](types.lsrk) SHA-256
`1179b1e13d9842059808def9b316b95a8f9365ab12fccbcbb3e578783cc24680`
is the definition site for the original shared records and sums. Changes go
through the lead. Use the same declaration once per graph, including
dependency types from their original vendors. Private implementation
details and checked constructors stay private to their group. Use
`Cp`, `CP_`, `cp_` and `test_cp_` prefixes and include the group in local
names. README maps the public surface. For extensions use the Rust
receiver as the K name prefix.

At compiler 2f0700f0 copy the frozen file unchanged to the scratch
sibling directory and use e.g. `from "types.lsrk" import CpMeasurementToken`.
Public fields are integers. Shared sums are records with a closed integer
tag in source declaration order from zero unless otherwise specified.
Use the declaration order of the particular Rust enum even if several
share one payload layout. Never trust a constructed descriptor to imply
validity. Check discriminants, flag bytes (0/1), spans, UTF-8, ids, epochs
and domain bounds before use. `*_bits` transports raw IEEE payloads.
Use u32 indices, lengths and dispatch tags, u64 byte totals and counters.
An optional arena index reserves 0xffffffff. Use a presence flag where
every pattern is legal. Spans are half open, field references are indices
into the corresponding typed table, string ids address its text pool.

**Native and wasm32 imports.** Copy the unchanged types file beside each
consumer. Import each record by name. Declare functions taking and returning
these records in a sibling module and import those functions by name.
Both consumers must import the records they mention. Do not copy any
declaration. The three-module experiment in oracle/schema.py sends all
90 records through a sibling function and back, checking all 473 fields.
Native and wasm32 each certified 181/181 sites. The native three-arm
test and the Node replay both passed. The index scalar suite now imports
the types file. The portable session suite imports clock and turns.

**Build order.** With compiler 335a4d45, copy the exact types.lsrk
beside each native owner. Import only the records the owner uses.
The index imports CpMeasurementToken. The session imports
CpInstruction, CpLiteral and CpTimeContext. The helper generator
verifies the entire frozen schema before replacing that prefix
with the used imports. Keep executable helpers in the owner entry
file. Sibling functions still fail in --owner mode. Order the
dependency declarations in their own published order, group functions
in TSV order, caller after callee, then one owner.

For ordinary native and wasm32 modules, an imported function can edit
shared records, numeric row slices and borrowed arenas. Import each
named type from its defining file, including nested types. The loan
probe in oracle/schema.py edits a nested record and appends a token
to the caller's arena through a sibling. The nested wrapper belongs
only to the test. The shared schema is unchanged. An arena loan
lasts within one invocation. A persistent handle still needs the
native owner build. Compile the upstream regions provider in its own archive
and include it in the final link. Never
translate callback logic into a host closure. A link indexes an explicit
dispatch table. At cycles, split prepare and commit and exchange command
rows or completion rows. An empty needs column spelled `-` means a
standalone group can start with table inputs now. It does not imply a
whole integrated call can already run. Supply tests with borrowed
fixtures for later producers. Document any local K stand-in.

## Combined build

The root check visits landed groups in GROUPS.tsv order. Group checks
run on disposable copies so generated evidence never overwrites a
writer's checkout. Keep a group check at `<group>/check.sh`. A group
can list its production fragments in `<group>/join.txt`, one group-relative
path per line, in local definition order. Otherwise the lead discovers
the group's production K. Keep owner declarations in their own file.
Include vendor projections in the group manifest only when the lead
has assigned the definitions to that group. Bytecode supplies its plan
reader and base_compare. The lead supplies the complete base fields and
number sources from 006 for both links and lists, including
base_read_decimal and base_float. A standalone group can retain its
own copies in join.txt. The parent checks them against published
snapshots and selects the shared copies once. Display supplies the plan layout and base radix.
The lead selects SC_NONE and sc_flag once from the unchanged common
schema for sites and native. Both standalone selections may also include
them. The lead compares each present copy with the common declaration
and elides it only on an exact match. The join rejects other duplicates before
compilation, including constants. It includes the frozen schema once, elides imports of
names provided by the joined graph and builds a single native library
with CpSizeIndex. Every additional owner also gets a build against the
same helpers. Put requests for shared declarations in NOTES.md under
`## For the lead`. See LEAD-NOTES.md for decisions.

## Ownership and calls

CpSession is the one persistent session writer. Arena sets below are
parts of that owner, lent to group functions synchronously. An isolated
CpSizeIndex can own the same index store in standalone builds. A
CpSessionRoot is a description, never an owning pointer. Hold the
decoded Plan and its text, schema and read-only link tables from admission
through final reader retirement. Release each retained reference once.
Core owns core slots, layout and publication epochs. Data owns the book
and its issued tickets. Eval owns execution stacks. Retain identities
across a yield and revalidate the session, slot generation, sequence and
epoch before staging a reply. Only the group named below writes a given
arena. Session requests release through the same writer.

The following operations prefix names with `cp_`. Inputs named plan,
code or rows are synchronous read views. Output ranges name initialized
prefixes in the indicated writer. Return a scalar status across modules,
with requested output fields in caller slices in record order. Zero means
success for fallible operations. A bool predicate is directly true/false.
A resumable call also returns CpProgress with charged work, credit left
and publication count. Preserve the domain and cause in CpFault.

| Group | Inputs and operations for consumers | Storage, publication and release |
|---|---|---|
| index | UTF-8 keys, estimate, token, height, port. size_index_new, replace_keys, push_front/back, prefix, window_led, capture/restore_anchor, arm, rollback, disarm | One index owns key membership, row heights, sum and minimum epoch trees, journal and generations. A list arms before edits. Undo on refusal. Disarm retires preimages. Dispose when the window dies. |
| catalogue | Schema plus target flags to name, lookup_for, unread_key, supports, sources_kind | Build immutable catalogue, masks and vocabulary in K. Inspection owns temporary key strings and source classifications. Drop per scan. |
| bytecode | Plan code to scan_walk, literal, closed_words, orders, clipboard and command/source queries | Scan owns operand stack, ordered instructions, visited derives and text result until caller copies it. |
| clocks | TimeContext, property changes, frame and clock to live_times_stage, due, gate_step and reschedule_live | Own timer keys, phases, live text, reservation and due candidates. Transfer only on accepted turn and clear removed nodes. |
| paint | Plan declarations, evaluated value and slot to prepare, bind, paint_op, paint_rows and reader | Own baked operands, palettes, animation stops, shadows, keys and dynamic operations. Release replaced entries after reader retirement. |
| links | Selection, driver capabilities, region descriptors and properties to regions_with, carried_kind, column and publish | Own immutable product, region, column and route links. Emit typed column writes, never mutate mounted state directly. |
| display | Plan, code and arm facts to display_in_scope, grid_templates, selection_binding and tier2_text_promotions | Scope owns frame readiness, call order, cycle marks, alternatives and diagnostics. Free after inspection. |
| sites | Node, ancestor and literal facts to ancestor_nodes, bound_overflows, native_bar and hidden_label | Own traversal scratch and site facts. Copy to mounted site arena on success. |
| native | Host, masks and plan to native_tables_select, check_sheet, command_targets_resolve, presentation policies | Own checks and command maps until validated. Publish selected immutable native table rows only. |
| lists | Binding and style facts to uses_window, margin_parse, options and cells_apply | Own option parsing and cell program. Release bound program with list. |
| rows | Occurrences, keyed identities, frame and writes to rows_whole, rows_turn, prepare_install, install, remade and run patch | Own kept rows, position maps, nested frames, read sets, key and payload charges. Stage old roots until acceptance. Retire only dropped instances. |
| data | Ticket plus completion, previous book, guard and terminal snapshot to deliver, landing, check_all_tabs and types_compatible | Own pending reply, guard and carry rows. Preserve answer commitment independently of follow-up refusal. Drain invalidated tickets once and release old plan after reload. |
| styles | Declaration, links, environment and operands to bind_style, theme, resize, column staging and translate | Own dynamic styles, fonts, pane state and wire builder. Publish only validated wire bytes or committed style rows. |
| tabs | Link and kept row views to tab_panels, tab_regions_with and tab patch | Own panel facts and waiting holes. Apply selected order with row patch and release replaced facts after commit. |
| windows | List options, index, rows and scroll port to list_prepare, forest_prepare_turn, exchange, window_feedback and seek | Own list registry, retained index per list, zero set, render scratch, mount generations, readers and staged measurements. Commit with rows, undo all armed indexes on refusal. |
| admission | Plan, product and data masks to links_admit_linked, inspect_selected, direct, needs_session and require_supported | Own ordered census, findings and driver selection. Only accepted plans yield CpAdmitted. Drop diagnostic scratch on failure. |
| session | Admitted, constraints, launch and action/completion rows to boot_linked, action, settle, resize, hooks and turns | Own core session reference, mounted sites, graph, candidate, command outbox and journal. Sole commit and close authority. |
| window_cases | Boot, action, scroll and feedback traces through session | Oracle owns windows, stream, page and ordered-turn expectations. |
| session_cases | Boot, refusal, retry, delivery, route and settings traces | Oracle owns budget, capability, event, component and retained-work assertions. |
| region_cases | Compiled plans, values and traps through admission and session | Oracle owns region, slot, expression, NaN and unit cases. |
| display_cases | Display, fill, flow, overflow and window fixtures | Oracle owns admission and mounted display comparisons. |
| hello_cases | Remaining hello, description, grid, offset and selection fixtures | Oracle owns public layout and visibility comparisons. |

Reserve before modifying a published root. Charge attempted work even if
a later operation refuses. During settlement collect reads, candidates,
effects, time updates and release lists, then reserve publication and
commit the core turn before installing staged roots. On ordinary failure
discard candidate allocations and undo edits in reverse. Preserve prior
published state and any separately committed answer. Cancellation unwinds
the same scope. A trap discards unpublished state with charge unknown.
Never resume a poisoned owner. No slice or mutable projection survives
a call. Session close drains outstanding work before releasing stores.

The native libraries share a graph of helpers. Build each owner with
`--symbol-prefix cp_<Owner>_` so a final executable can link all of them.
The combined check forces every archive member into one native link.
The integration harness uses the same technique for its session and
index libraries. Each owner must use its own generated bindings.

## Independent entry points for the remaining production groups

The dependency list orders the joined build. These four groups can also
start from borrowed plan tables or slot fixtures before all producers
land. This does not change path assignments or any shared declaration.

* **styles** can start with theme.rs. Use the plan's UTF-8 pool and
  spans for theme rows and return the original value span for a matched
  colour, family or scalar. Keep the kind, role, slice count and stack
  declarations available. A literal probe does not need paint or display.
* **admission** can implement state/selection.rs and the data and
  failure-record predicates in admission_support.rs first. Expose
  `cp_direct(code: Slice[u8], load: u8) -> u64`. The low 32 bits
  are the decoded operand. Set bit 32 for presence, return zero for
  absence. The selection decision consumed by session is a bool after
  opcode support lookup. Preserve usage key presence even at count zero.
* **tabs** can scan panel sites first with plan node, arm, region,
  binding, derive, bytecode and string views. Use cp_direct above for
  the two literal forms. Return ordered node ids in caller storage.
  Candidate and retained views of CpPanelFacts come later.
* **windows** can start from the usable index and mount generations.
  A slot word has generation high and slot low. Fixture inputs supply
  the ordered child lists, spacers and retired slot ids. Window code
  owns traversal order and generation reuse. The rows and lists writers
  will supply the linked producers.

The region_cases writer can start with numeric actions and the
refused quotient in tests/expressions.rs. The session owner evaluates
one root derive on candidate writes using op 25. Retain the original
failure and retry inputs. This covers the slot and derive path only.
Three other test groups have a starting point in the linked adapters.
Window cases can harvest the compact band from revealed_tests.rs and
replay window_led with the real gap and measurements using CpSizeIndex.
Display cases can project binding frames from bound_display.rs using
display/oracle/integration.py and the scope and block entry points.
Hello cases can start with the choices in grid_columns.rs and the
selection checks in selection.rs through display/entry.lsrk. Preserve
each compiled fixture and its assertions. These are entry points for
collecting real cases. Continue to withhold whole-file credit until
every case runs against K.

The session helper join selects the core-eval wire decoder, lowering,
frame, expression, local binding and value operations. The complete
list is in session/oracle/source.py under evaluator(). Reuse these symbols when
accessing Format 7 instructions. Keep the dependency source unchanged.


## First group merge

At 95645d51d the joined graph uses the shared wire reader for both
bytecode and session. Clocks brings in the unchanged integral and
remainder functions from snapshot 005 and num records, writer and
date code in that order. Native uses base_whitespace from snapshot
004 in addition to the existing UTF-8 functions. All dependencies
precede their callers. Group checks use a disposable copy of the whole
crate, including index. The same copy supplies the final build. This
keeps a merge during a long integration run from mixing source revisions.

Run `python3 -B oracle/ledger.py` at the crate root with RUST_TREE set
to validate ownership, kind, physical lines and K paths. Add `--all`
to print the 115-file view. The build reads sizes from inventory.tsv.
Under WORKAROUNDS R6, keep exactly one claim per Rust path. The lead
index check uses the root CSV. Each remaining group keeps its own CSV.
A group without a claim contributes untouched paths from the inventory.

## Current base and group builds

The lead now vendors snapshot 007 under vendor/base, including libm
and its license. Keep its published sibling paths. Use the complete
base_flags, BASE_PAGES and BASE_FLAGS definitions when projecting
base_whitespace. The parent copies the numbered snapshots and
refresh.py into the temporary tree next to engine/core-plan so that
relative group checks see the same inputs throughout the run.
CP_BASE_DIR points to the published base directory in a checkout
and to that frozen copy in a child runner. PAINT_SNAPSHOTS points
to its snapshot directory. Each group remains the sole writer of
the files it vendors.

## Shared interfaces after compiler update 6

The original 90 layouts in `types.lsrk` remain frozen. Each new
shared declaration has one defining module under `shared/`.
Import a record directly from that module. Import its operations
from their defining sibling. Owner entry files still need joined
executable bodies. The checks exercise ordinary cross-module calls
as well as the owner projection. Published layouts stay fixed. Add
a distinct record if a layout must change.

`SEAMS.tsv` covers the 17 partial source files at 03cc742837.
Each line counts the entire physical length of each waiting path
once. Paths overlap between lines. Across the inventory they cover
11,232 distinct lines still partial. The additional 1,999 lines
in the CLI entry count three downstream consumers once across
both requests. They are outside the crate totals. The closed 169-line boot row
remains on its two adopted interfaces for traceability. The list excludes solved interfaces and
the census discrepancy. Rust-held adapters in complete groups
are not new coverage claims. A published interface has tested K
code available to consumers. Adoption requires a consumer using it.
Neither state promotes a whole file by itself. Retain the adoption
history with its original path weights when a row becomes complete.
Use `NEEDS.md` for dependencies owned by another crate and
`EXPORTS.md` for the supported K entry points.
