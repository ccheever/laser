# Static web controls

This group implements the control policy between events and hooks. See
[the integration plan](../PLAN.md) and [coverage](coverage.csv) for the
scope of each claim. The table specifies the intended boundary, including
items still in Rust. K entry points have the prefix `web_control_`.

| Rust item | K counterpart | State and lifetime |
|---|---|---|
| admission::Decision {class, awaited, clause} | WebDecision, decision | Immutable rule strings indexed by the classification owner |
| Admission {decision, interactive, fields, frozen}, for_plan, location | WebAdmission, admit, result origin | Document owns the verdict, first cause and ordered site maps. Projection borrows them |
| hand, outside | hand, outside, reference | Wrapper takes a reference once, document retains the original |
| writer, absent, mark, notes | writer, mark, notes | Build supplies writer availability. K owns refusal, result prefix and ordered diagnostic bytes |
| gesture_values::slots | slots | Borrow the frozen subset of the document map, no second cache |
| facts::unconditional, listened, ColdControls::cut | unconditional, listened, cut | Plan owns ancestry and lowered events. Cold document receives structural flags |
| Hooks::retires, all_read, closed, blocked, door, present_repair, return_order | flags, fragment | Hook owner supplies flags, K returns selection bits and writes exact fragments |
| facts::tested | tested | Caller lends tests in order and receives the conditional bytes |
| ControlSource {site, tag, test_id, source, parts} | WebControlSource | Site indexes and optional string references live with the needs report |
| Needs {early_input, early_input_source, controls, control_sources, union}, needs | WebNeeds, needs | K selects ordered sites, parts and union for each document |
| Needs::readonly_sites, readonly_diagnostic, editable | readonly, diagnostic, editable | Iterate selected sites in order. Provenance supplies ranges |
| text::Reader::{Single,Multi,Either,Absent,Mixed}, join, input | reader_join, reader_input | Value tag with u32 handler index, no retained borrow |
| Hooks::single_line, input_text, fresh_only, drops_controls | flags, fresh | Pure queries and one fresh flag delta returned to hooks |
| Hooks::text_activation, text_history, text_rows | text, history, text_rows | K owns script selection and row deltas. Hooks owns the shared activation fallback |
| Hooks::ordinary_activation, ordinary_bootstrap, ordinary_rows | ordinary, bootstrap, ordinary_rows | K emits native writer, restoration and row fragments for interfering bindings |

Build in lexical order next to the frozen types module. Synchronous calls
borrow their inputs for one invocation. Writers publish only nonnegative
lengths, with -1 for capacity, -2 for malformed text and -3 for invalid
tags. A failed draft is discarded. A retry starts with a fresh destination.
No script executes in the generator.

Run `./check.sh` with the pinned tool environment and RUST_TREE pointing
at Exact3. Use `./check.sh bench` for paired samples. Shipping Rust stays.

## What runs

Use `./check.sh k` for the isolated library, Lean, Rust reader and cold
probes, the three K test builds, a reader mutation and wasm replay.
`./check.sh differential` also recompiles the unmodified Rust suites and
the harvesting wrappers, checks the committed vectors, generates text
and JSON inputs, samples mutations and checks the join with embed and events.
`./check.sh` includes the integrated suites and writes evidence even if
a Cargo suite fails. It uses the host's offline runner for fixtures.
`./check.sh bench` writes paired reader and activation samples. Use
LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN, RUST_TREE, LASER_CACHE_DIR
and CARGO_TARGET_DIR from the port environment. The K build needs no
Rust source. The differential and integration harnesses need the pin.

## Calling conventions

Join the 16 top-level K files lexically, beside types.lsrk and the
unchanged text and JSON modules in vendor/base/006. Column numbers and
indices start at zero. Cross-table references in the admission buffer
instead name absolute rows, starting at one. Zero means absent.

* `admit` takes an immutable u32 buffer, equally long mutable scratch
  and room for six result words plus three per node. Every input row is
  eight words. Header counts are nodes, regions, slots and actions,
  followed by router row, selected-route bit, writer absence and zero.
  The four tables follow in that order. Node and region rows carry
  control kind, flags (included, repeated, pressed button, cold absent),
  parent and enclosing region. Slot rows carry owner and persistence.
  Action rows describe argument count, instruction count, parameter
  load and index, store target, return bit, write count and first write.
  Remaining rows carry handler (1), binding (2), action write (3),
  external trigger (4), mutation (5), handler read (6), binding read (7)
  or region read (8). See oracle/plan.rs for the exact field order.
  The plan owner validates its generation before lending these views.
* `admit` returns the number of words used. The first six are rule
  number, first cause row, interactive bit, awaited bit, field count and
  frozen count. The ordered triples are zero-based site, zero-based
  slot and frozen bit. The caller owns the document result. K owns all
  draft writes. Scratch can be reused immediately, including on refusal.
  `pure`, `initial`, `literal`, `unmatched` and `reference` implement
  ColdS0 predicates, literal recognition and the reference-writer choice.
  `writer` supplies the availability bit for both writer and absent.
* `needs` accepts the document flags and site facts described in
  needs.lsrk. It writes masks in plan order and returns the union plus
  the early input bit. `report` and `source` package borrowed handles.
  `json` writes the report with ordered controls, ranges, optional strings
  and labels. The JSON input layout is documented in report.lsrk.
* `flags`, `row_flags` and the byte writers take the hook bits from
  oracle/adapter/flags.rs. `ordinary_rows` and `text_rows` produce
  attributes, record, binding, rebind, listeners, press and click in
  parts 0 through 6. Ordinary part 7 is prepended to the caller's retire
  suffix. Reader values use the low byte for the tag and the next four
  bytes for an index. The document keeps all interned static strings.

## Limits and evidence

Rust retains the borrowed plan and source map, active bytecode walks,
the initial expression evaluator and its slot and derive storage, the
verdict cache and the report collections used by sibling Rust modules.
K writes the JSON bytes. The adapter parses the finished bytes into
serde_json::Value for the Rust build entry. The host also supplies the
lowered events, node and region facts, structural hook mask, and the
shared activation function owned by the hooks group. These are the
boundaries of the partial rows. See NOTES.md for the remaining joins.

The 90 cases have two routes to K. The web tests use the traced adapter
in 86 cases. The other four run an independent engine or kernel oracle.
The harness sends those inputs through K-produced scripts in a Node
test double and the vendored K range kernel. See research.md for the
scope of that comparison. The group checks and the full Cargo result
are recorded separately. The group remains experimental.

### Scaffolding

The 1,567 production K lines exclude vendor files. Under oracle, adapter/
contains 562 Rust and 34 Python lines. The harvesting and adapter paths
share 288 Rust lines in plan.rs and inputs.rs. The remaining 2,276 top-level
Rust, Python, JavaScript, shell and private K test lines are harness code. No
generated binding, test double, vector, dependency or harness contributes
to the six source-file counts.

To repeat the combined build separately, set TMPDIR to a fresh scratch
directory and run `python3 -B oracle/joined.py` from here. The default
checks embed, events and controls. Four lowered event rows also exercise
eight listener outcomes across ordinary and text fields. Append `all`
for every currently landed web group. The latter currently stops on a
duplicate private records declaration. The dependent suite writes two
JSON reports to target/ under the checkout. The runner prepares that
directory in each disposable copy.
