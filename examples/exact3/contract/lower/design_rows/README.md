# Design rows

This is the interface for the three paths delegated in [PLAN](../PLAN.md).
The [ledger](coverage.csv) records actual implementation and evidence.
Shared types come from the frozen sibling. A synchronous projection lends
one generation of syntax, interned spans, strings, types, declared fonts
and folded entries. No handle or edit loan crosses generations.

| Rust item | K counterpart | Owner and lifetime |
|---|---|---|
| rows::Left, words, roles, computed, reaches, reach | ClLeft, cl_rows_folded, cl_rows_left_reaches, cl_rows_reach | Capture owns retained sets. Each query owns its closure |
| Row, attr, places, fonts, computed, within | ClRow, cl_rows_capture, cl_rows_materialize | Scan owns representative rows and ordered place lists until capture transfers them |
| Said, grouped, kept, typed | ClDesignSaid, cl_rows_grouped, cl_rows_kept, cl_rows_typed, cl_rows_program, cl_rows_calls, cl_rows_types, cl_rows_lexical, cl_rows_unify | Scan lends occurrences. K selects representatives and typing requests |
| Typing, new, pushed, eq | ClTyping, cl_rows_typing_new, cl_rows_typing_pushed, cl_rows_typing_eq | Generation owns immutable scope and shape handles. Push creates a new scope |
| Fonts, of, font_row | ClFonts, cl_rows_document, cl_rows_font_class, cl_rows_class, cl_rows_fonts_of, cl_rows_font_row | Scan retains class and own attribute IDs and the declared snapshot |
| Declared, new, FontFile | ClDesignDeclared handles, cl_rows_measure, cl_rows_catalog, cl_rows_declared, cl_rows_snapshot, cl_rows_font_step, cl_rows_stale | Capture retains paths, resolved identities, u64 lengths and optional times through last query. Host supplies filesystem observations |
| Place, row, at, literal, element, order, index, plain | ClPlace with the same fields, cl_rows_place_plain | Group owns source and diagnostic spans and build order |
| Broken, row, error, check, first_failing | ClBroken, cl_rows_messages, cl_rows_style, cl_rows_preview, cl_rows_ask, cl_rows_service, cl_rows_review, cl_rows_check, cl_rows_first_failing | Query owns candidates, before and after decisions and ordered failures. Caller owns published row/error pairs |
| inherit::dials, unsaid, unsaid_kind | cl_theme_inherit_dials, cl_theme_inherit, cl_theme_inherit_kind | Bound theme owns ordered inherited entries until the last read |
| Lowerer::inherited_attr, without_inherited, partition_inherited | cl_theme_inherit, cl_theme_inherit_partition | Lowerer owns stable kept and optional omitted attribute IDs |
| control_roles::Rows, of, all | ClRows layout with private ClDrBranch intervals, cl_control_roles_rows, cl_control_roles_all, cl_control_roles_needs_styles | Per-element branch storage is private. Class and own attributes borrow syntax |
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
the quiet sink. The internal cl_rows_lend checks the
active job, typing and scan ticket in K. The Rust query does not
expose these handles. See the K-only lifecycle test in oracle/loan.lsrk.
The standalone overlay calls the original sibling implementations of
tags, classes, icons, theme, values, fonts and type services. Joined mode
adds the parent's available replacements. No Rust code is part of the K
build. Neither test overlay edits the shipping crate.

The integrated query uses cl_rows_folded for Left and row reads.
The earlier cl_rows_select and cl_rows_left_reaches have direct
replay evidence only (rung 2). Each query uses a shared design
and fold handle for candidate selection. K builds the synthetic
overlay, seals checker diagnostics and renumbers survivors on retry.
The adapter supplies unchanged declarations to Forma's checker.
Profile selection and binding still use the design provider. Each binding uses cl_rows_theme
to select the default tuple text and pass the inherited flags to
the dial reader. The shared class index selects the current source
for Fonts::of. K reads the styles namespace through the syntax
lease and filters explicit overrides. Class choices still use the
class sibling. At capture,
each representative and each place has an independent ClOccurrence.
Failure ordering uses the original source span via cl_classes_span. Construction of the actual Declared object and ClTyping
payloads in the retained generation is still Rust work. K selects the
first font snapshot from packet flags, including an empty snapshot.

The local type table assigns structural identity for grouping.
K resolves lets against the checked scope walk. It also unifies both
ternary arms with the algebra provider and maps mismatches to Unknown.
Rust still supplies root names and members. The style callback uses the
shared root dispatcher. cl_rows_ask uses ClRowCheck to issue each
font, leaf, component, token and style request, accept one reply and
publish the row verdict and first error. cl_rows_service is now an
internal call on this path. The adapter supplies the selected provider
result and echoes the serial. Font callbacks look up K measures and
reuse one ClAssetCatalog per declared snapshot per preview. K folds
ASCII keys, retains distinct aliases and resolves the first matching
declaration. The caller retains the face pairs and original stacks. The selected failures use the shared message arena
and preserve the original expression span via a loan.

## Reproduce

Run from the group after loading the port environment. Supply LASER,
LASER_LEAN_CHECK, LASER_CACHE_DIR and the pinned Rust toolchain.
Set RUST_TREE to the reference tree. The fallback is EXACT3_BASE.
Pin discovery uses KPORT, or K_PIN and EXACT3_PIN when KPORT is absent.
The runner checks the actual compiler version and every linked base
file against the newest snapshot in the checkout. Use a separate
CARGO_TARGET_DIR for concurrent jobs. When omitted, the runner creates
a temporary directory and prints the evidence path.

* ./check.sh compares a fresh Rust harvest with the committed JSON
  lines, runs Lean, three-arm replay, targeted faults, Wasm, matched
  stock and integrated Cargo suites and a million generated inputs.
  It checks successful returns for every entry in oracle/adapter/entries.txt
  and repeats a real witness for each entry with the binding skipped,
  with the exact scalar and output slices replayed from the successful
  run in place of K, and with an error after a completed call. Seventeen
  entries also run with the actual K answer replaced by a refusal. Cargo uses offline
  locked resolution. All fresh reports and vectors are under
  `$CARGO_TARGET_DIR/design_rows`. An existing evidence.json in the
  checkout stays untouched. The parent stages a copy without that file
  and receives a fresh one there.
* `env -u RUST_TREE -u EXACT3_BASE ./check.sh k` builds the K library,
  checks the compiler pin and verifies the linked base snapshot with no
  Rust inputs.
* After either build, `python3 -B oracle/limits.py` runs nine native
  storage stress tests against the generated static library. Keep
  CARGO_TARGET_DIR set to the build directory for this command.
* `./check.sh sweep` reruns changed entries in the current mutation
  manifest. `bash oracle/sweep.sh retention` samples a single file.
  The latter writes a TSV in scratch. Review all survivors before
  updating the committed TSV and digests. Both modes use seed 71,
  40 faults and two jobs. The first stage replays just the selected
  tests under Wasm. Survivors also face three-arm parity. The
  equivalence proofs are in mutation-survivors.tsv.
* ./check.sh joined invokes the parent in scratch. Assembly failure or
  the parent exit code is recorded in the scratch joined.json.
  The scratch join uses the published collections and assets helpers
  to include their standalone Plan writers and kernel-style module.
  Two local params functions get private names to avoid collisions.
* ./check.sh bench runs seven alternating optimized Rust and K batches
  of 200,000 plain places. Each pair checks the same six output words
  by checksum. The final line reports combined child peak RSS in KiB.
* ./check.sh harvest prints the fresh vector path and runs the same
  drift check. Intentional updates require reviewing the scratch file
  before replacing the snapshot. Keep the ordinal selectors in
  oracle/seeds.py in sync.

Each generated input also exercises the quiet row request loop and
declared catalog. The reference sequence follows judge, with expansion
and physical IDs supplied by the Rust tags module. The font lookup
oracle uses Rust byte-slice eq_ignore_ascii_case on ordered aliases.
The generated run compares 2,048 preview requests against the
original fold loop, including refusal and the order of the surviving
expressions. It also compares full diagnostics for 5,000, 10,000
and 20,000 attributed select siblings. The evidence records Rust time,
projection time and K time separately. The supplemental retained query
checks all 441 ordered pairs of 21 closed type inputs through typed.

Generated cases compare original Rust functions with the K ABI in
one test process. A failure reports the first ordinal and generator
word. UTF-8 acceptance follows Rust str::from_utf8. The control snapshot
copies raw u64 payloads, including signed zeros and NaN payloads. For
computed values NaNs are compared by class. Formatting handles NaNs as
one spelling, while structural expression equality treats them as
unequal. Finite values and infinities retain their exact bits.

The mutation manifest binds the verbatim implementation, trimmed test
program, selected Rust records, compiler pin, complete join, group
vendor bytes, replay scripts and shared types. The default check
verifies the input and TSV hashes before the expensive tests and
again at publication. The archived eight-fault samples are separate,
with their original pins, source and TSV hashes. They supply no
current compiler hits. A mismatch never changes a sample's category.

The Rust harvest checks the controls schema and includes both orders
of duplicate role spans. JSON Lines records end at LF only. U+0085
is an input to the class splitter. The generated differential exercises
16 control shapes in each block of 64 inputs. It also measures how
often the original class provider is called on absent, invalid,
named and conditional values, and checks K's selected class ordinal.

Wasm keeps the imported forma_materialize and forma_probe_fold
functions private because they lend arenas. The check records the
SHA-256 of that join separately. Both builds run the same group tests.
