# Design rows

This is the interface for the three paths delegated in [PLAN](../PLAN.md).
The [ledger](coverage.csv) records actual implementation and evidence.
Shared types come from the frozen sibling. A synchronous projection lends
one generation of syntax, interned spans, strings, types, declared fonts
and folded entries. No handle or edit loan crosses generations.

| Rust item | K counterpart | Owner and lifetime |
|---|---|---|
| rows::Left, words, roles, computed, reaches, reach | ClLeft, cl_rows_select, cl_rows_left_reaches, cl_rows_reach | Capture owns retained sets. Each query owns its closure |
| Row, attr, places, fonts, computed, within | ClRow, cl_rows_capture, cl_rows_materialize | Scan owns representative rows and ordered place lists until capture transfers them |
| Said, grouped, kept, typed | ClDesignSaid, cl_rows_grouped, cl_rows_kept, cl_rows_typed, cl_rows_program, cl_rows_calls | Scan lends occurrences. K selects representatives and typing requests |
| Typing, new, pushed, eq | ClTyping, cl_rows_typing_new, cl_rows_typing_pushed, cl_rows_typing_eq | Generation owns immutable scope and shape handles. Push creates a new scope |
| Fonts, of, font_row | ClFonts, cl_rows_fonts_of, cl_rows_font_row | Scan retains class and own attribute IDs and the declared snapshot |
| Declared, new, FontFile | ClDesignDeclared, cl_rows_declared_new, cl_rows_font_step, cl_rows_stale | Capture retains paths, resolved identities, u64 lengths and optional times through last query. Host supplies filesystem observations |
| Place, row, at, literal, element, order, index, plain | ClPlace with the same fields, cl_rows_place_plain | Group owns source and diagnostic spans and build order |
| Broken, row, error, check, first_failing | ClBroken, cl_rows_service, cl_rows_review, cl_rows_check, cl_rows_first_failing | Query owns candidates, before and after decisions and ordered failures. Caller owns published row/error pairs |
| inherit::dials, unsaid, unsaid_kind | cl_theme_inherit_dials, cl_theme_inherit, cl_theme_inherit_kind | Bound theme owns ordered inherited entries until the last read |
| Lowerer::inherited_attr, without_inherited, partition_inherited | cl_theme_inherit, cl_theme_inherit_partition | Lowerer owns stable kept and optional omitted attribute IDs |
| control_roles::Rows, of, all | ClRows layout with private ClDrBranch intervals, cl_control_roles_rows, cl_control_roles_all | Per-element branch storage is private. Class and own attributes borrow syntax |
| note_accent, unreachable | cl_control_roles_note_accent, cl_control_roles | Context owns contrast snapshot. K owns traversal, grouping and warning bytes through publication |

## Current ownership

The table describes the producer contract. K owns the control and
inheritance decisions, branch lists, dial selection, ordered partitions,
diagnostic grouping and text. K maps retained occurrences to rows and
contiguous place lists. It builds the type program, requests file
observations, traverses token dependencies, selects which design to
consult, and remaps, filters and orders failures. All temporary arenas
end with the invocation. The caller publishes only a successful prefix.
[NOTES.md](NOTES.md) specifies the borrowed inputs and result codes.

The rows port is partial. In the integration overlay the Rust capture
still stores the long-lived scopes, shapes, expressions, font declarations
and contexts. K interns their encoded values, selects
leaves through the design visitor and maintains the scope and operand
stacks. Rust supplies answers from live provider objects and implements
the quiet sink. A real design scan and
bound theme generation are needed to move those lifetimes into the job.
The standalone overlay calls the original sibling implementations of
tags, classes, icons, theme, values, fonts and type services. Joined mode
adds the parent's available replacements. No Rust code is part of the K
build. Neither test overlay edits the shipping crate.

## Reproduce

Run from this directory after loading the port environment. Supply
RUST_TREE, LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR
and the pinned Rust toolchain. Pin discovery uses KPORT, or K_PIN and
EXACT3_PIN when KPORT is absent. Use the same frozen sibling and manifest
order as the parent.

* ./check.sh freshly harvests Rust, compares the committed JSON lines,
  verifies and builds K, runs three-arm replay, targeted fault injections,
  Wasm and the two Cargo suites. It requires completed calls for every
  binding in oracle/adapter/entries.txt, reruns one witness per binding
  with that call skipped, validates the sampled fault logs and
  writes evidence.json. Cargo always uses offline locked resolution.
* ./check.sh sweep additionally runs kmutate on every production file.
  The one recorded equivalent survivor is documented in mutation-survivors.tsv. All targeted injections
  remain mandatory in the default check.
* ./check.sh joined assembles every landed group and runs the parent's
  own adapter runner with this group's install hook in a private input
  tree. The report preserves the parent exit code in joined.json.
* ./check.sh bench runs seven alternating optimized Rust and K batches
  of 200,000 plain places. Each pair checks the same six output words
  by checksum. The final line is the peak RSS for the combined process.
* ./check.sh harvest intentionally refreshes the vector file and reruns
  the default checks. Keep ordinal selectors in oracle/seeds.py in sync.

The eleven production files contain 1,381 K lines, excluding unchanged
vendor copies. The top-level oracle programs, including private K probes
and the benchmark, have 2,166 lines. The adapter directory has 1,652 lines
including its installer. Counts exclude check.sh, generated bindings,
vectors, the entry list, the reproducer and measurement data.
