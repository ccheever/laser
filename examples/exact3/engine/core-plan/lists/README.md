# List admission, geometry and cell programs

This group owns the three list sources in GROUPS.tsv. The frozen schema
in ../types.lsrk supplies CpMargin and CpOptions. Each call borrows its
inputs synchronously. A successful call publishes only the returned prefix.
A refusal publishes nothing. Session releases the backing storage with
the list. No operation yields or spends a session credit.

| Rust interface | K interface | State and lifetime |
|---|---|---|
| lists::EXTENT, VIEW | CP_LISTS_EXTENT, CP_LISTS_VIEW | Immutable diagnostic bytes and synthetic declaration |
| lookup, owned_option | cp_lists_lookup, cp_lists_owned_option | K selects a lowering or property classification |
| uses_window, enabled, fallback_eager | cp_uses_window, cp_lists_enabled, cp_lists_fallback | K scans borrowed binding facts in declaration order |
| Options, Options::read, estimate, initial, margin, follow_end | CpOptions, cp_options | K stages all four values and the referenced margin before publication |
| Margin, Default, parse, resolve | CpMargin, cp_margin_default, cp_margin_parse, cp_margin_resolve | K owns both binary64 values and unit tags by value |
| every_value | cp_lists_every_value, cp_lists_predicate | K tests the literal or closed alternatives against the selected predicate |
| window_regions, window_arms | cp_lists_window_regions, cp_lists_window_arms | K builds ordered region pairs, arm owners and filled definition set |
| inspect | cp_lists_inspect | K owns row and box checks and emits ordered reasons paired with admission sites |
| repair, repair_for | cp_lists_repair, cp_lists_repair_for | K owns the advice table and append order |
| cells::pads_rows, rules | cp_cells_pads_rows, cp_cells_rules | K selects implied defaults and appends ordered rule descriptors |
| cells::select, authored | cp_cells_select, cp_cells_authored | K binds declaration fields and dispatch for the lifetime of the program |
| Cells::get, apply | cp_cells_dispatch, cp_cells_apply | K checks program kind and emits ordered implied fields on rendered nodes |
| lists::index | CpSizeIndex | Separate lead group owns the included geometry sources |

The adapter translates typed handles, borrows plan, bytecode, theme, style
and region provider facts, and passes operations to the original authored
renderers. Session owns the mounted graph. The provider contracts are inputs to this group.
See coverage.csv for the evidence level of each file.

Run `RUST_TREE=... ./check.sh` in the pinned environment. The benchmark
`./check.sh bench` measures alternating optimized parse and resolve calls
on the same margin corpus with a checksum, raw elapsed time and peak RSS.

The Rust generator reports its actual comparison and rejection counts.
Resolved margins use NaN class equality. Every other floating-point
result, including signed zero and both infinities, is compared bit
for bit. Parsed lengths must be finite. The extra resolution cases
supply infinite ports and a NaN port with a nondefault payload.

Each Cargo build uses debug assertions and omits debug information.
The original tree, observer and K-backed test build have separate
target directories. During the full check, the two mutation workers
run alongside Cargo after the portable checks finish. Each job tests
a disposable copy against the committed vectors using a private
compiler cache. The check also repeats the audit edits listed in
AUDIT-RESPONSE.md and checks the specific failure for each.

## Calls and data

The production fragments in join.txt take the frozen schema once.
For a standalone build, `python3 -B oracle/source.py` prints the joined
library, including the selected vendored definitions. It takes no input
from Rust. Use the pinned LASER and LASER_LEAN_CHECK, CARGO_TARGET_DIR,
LASER_CACHE_DIR and RUST_TREE in the environment. The full check also
uses kmutate on PATH, rustc 1.100.1, Cargo with the locked offline
registry, Python and Node. `./check.sh portable` runs through the wasm32
replay. Only the full invocation writes evidence.json. It exits nonzero
on any Cargo suite failure, including failures also seen in stock Rust.

The checked cp_lists_query entry takes borrowed u32 tables, string
bytes, an operation, an id, an argument and scratch output. A return
of zero rejects the request or unpublished work. 0xffffffff asks for
a larger output buffer. Other values count published words. Queries
do not retain pointers. Numbers are raw IEEE bits in low word first
order. Optional indices use 0xffffffff. Parent chains are checked in
linear time. If any parent index is at least its child's index, K
uses a temporary arena of byte marks to detect cycles.

| Op | Input | Reply |
|---|---|---|
| 1 | Whole plan | Uses window flag |
| 2, 3, 4 | Declaration | Enabled, fallback or row padding flag |
| 5 | Declaration | Reason or zero followed by options and margin |
| 6 | Declaration, starting order | Count and property, operand tag, value, order records |
| 7 | Contextual flag | Count and region, declaration pairs |
| 8 | Contextual flag | Counted arm owners then counted sorted filled definitions |
| 9 | Declaration | Count and reason, site kind, site index records |
| 10 | Kept flag | Zero or a tagged cell program with inset and declaration masks |

The first 18 words carry seven table counts, two theme facts, terminal
and inset settings, selection and property masks, image and kept flags,
contextual mode and two host flags. Node records use ten words, binding
records twelve, regions five, component use and slot pairs two and
component fills three. Remaining spans address handler ids, five-word
values and opcode, guard pairs. See oracle/adapter/facts.rs for the
producer and query.lsrk for validation. A caller with only a node-local
query can lend the declaration and its layout parent, translating ids
back to the plan after the call. List admission uses the whole plan.

Rust still owns the test plan, backing buffers, erased authored
program, callback handles and destinations. The adapters project
facts from the existing bytecode, theme, style, site and region
providers. K owns all list decisions, its local arm arena, program
contents, dispatch actions and output order. The bridge translates
field tags to host types and forwards requests to actual renderers.
Private Rust modules are replaced only in a scratch copy. The separate
observer leaves their bodies in place. The original source tree and
test files stay unchanged.

## Scaffolding

The handwritten Rust adapter is 643 lines across lists, facts, cells
and margin, including 242 lines of provider projection shared with
the observer. The oracle has 661 additional Rust lines, 29 Rust lines
in adapter/audit.rs for skipped-call controls, 499 Python lines,
270 K test lines, 14 JavaScript lines and four check.sh lines.
Generated bindings, test literals and vectors are excluded from these
counts. None of the scaffolding earns coverage.
