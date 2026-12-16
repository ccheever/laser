# Static web controls

This group implements the control policy between events and hooks. See
[the integration plan](../PLAN.md) and [coverage](coverage.csv) for the
scope of each claim. The table specifies the intended boundary, including
items still in Rust. K entry points have the prefix `web_control_`.

| Rust item | K counterpart | State and lifetime |
|---|---|---|
| admission::Decision {class, awaited, clause} | WebDecision, decision | Immutable rule strings indexed by the classification owner |
| Admission {decision, interactive, fields, frozen}, for_plan, location | WebAdmission, admit, origin, verdict | Document owns the verdict, first cause and ordered site maps. Projection borrows them |
| hand, outside | hand, outside, reference | Wrapper takes a reference once, document retains the original |
| writer, absent, mark, notes | writer, mark, notes | Build supplies writer availability. K owns refusal, result prefix and ordered diagnostic bytes |
| gesture_values::slots | slots | Borrow the frozen subset of the document map, no second cache |
| facts::unconditional, listened, ColdControls::cut | ancestor, unconditional, listened, cut | Plan owns ancestry and lowered events. Cold document receives structural flags |
| Hooks::retires, all_read, closed, blocked, door, present_repair, return_order | flags, fragment | Hook owner supplies flags, K returns selection bits and writes exact fragments |
| facts::tested | tested | Caller lends tests in order and receives the conditional bytes |
| ControlSource {site, tag, test_id, source, parts} | WebControlSource, source, index | Site indexes and optional string references live with the needs report |
| Needs {early_input, early_input_source, controls, control_sources, union}, needs | WebNeeds, needs, index, complete, json, token | K selects ordered sites, parts and union for each document |
| Needs::readonly_sites, readonly_diagnostic, editable | readonly, diagnostic, level, editable | Iterate selected sites in order. Provenance supplies ranges |
| text::Reader::{Single,Multi,Either,Absent,Mixed}, join, input | reader_choose, reader_value | Value tag and separate u64 handler index, no retained borrow |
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

Use `./check.sh k` for the isolated library, Lean, committed reader and
cold vectors, the three K test builds, a reader mutation and wasm replay.
`./check.sh differential` also recompiles the unmodified Rust suites and
the harvesting wrappers, checks the committed vectors, generates text
and JSON inputs, samples mutations and checks the join with embed and events.
`./check.sh` includes the integrated suites and writes evidence even if
a Cargo suite fails. It uses the host's offline runner for fixtures.
Focused tests must pass. For the two wider suites, failed names are
repeated against stock Rust. The comparison accepts only a matching
failure set with the same panic sites. The raw status and counts of
each Cargo invocation remain separate from this comparison.
`./check.sh bench` writes paired reader and activation samples. Use
LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN, RUST_TREE, LASER_CACHE_DIR
and CARGO_TARGET_DIR from the port environment. The K build needs no
Rust source. The differential and integration harnesses need the pin.

The 16 implementation files each have a kmutate sample with seed 1172
and a limit of 40. The check retains a result from oracle/sweep.json
only on the same compiler. It checks the hashes of the K files,
shared declarations, every vendored file, committed vectors, private
tests, wasm harness and mutation trial first. A changed implementation
gets a new sample. Changes to common inputs invalidate all samples.
Use `CONTROL_RESWEEP=1 ./check.sh` to audit all files independently.
A forced differential run uses up to six edits per file. Each unchanged
control copy must pass in wasm. Each differential or full check seeds twelve
semantic edits and replays the previously accepted token replacements
in oracle/regress.tsv. If the same operator occurs twice on a line the
replay tries both locations. It requires an assertion failure. A build
error or timeout fails the replay. To run that part alone, set TMPDIR to
a fresh scratch directory and run `python3 -B oracle/regress.py`.
This always runs the native maximum-length ancestry test too.
It needs a 64-bit host and cc. The tables reserve virtual address
space and touch only the pages used by the test.

The evaluator snapshot names the Exact3 K integration revision and the
hash of each input in vendor/engine/core-eval/snapshot.json. It supplies
the roster and the wasm test driver. Rebuild it with the same compiler
as the controls library. The native adapter borrows instruction bytes
from the plan and accepts no precomputed evaluation results.

## Calling conventions

Join the 16 top-level K files lexically, beside types.lsrk and the
unchanged text and JSON modules in vendor/base/006. The check compares
each of those files with both snapshot 006 and the newest snapshot.
The evaluator also checks each base dependency against the newest
snapshot. Column numbers and indices start at zero. Cross-table
references in the admission buffer name absolute rows, starting at one.
Zero means absent.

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
  suffix. The document keeps all interned static strings.
* `reader_choose` takes each reader's tag and full u64 payload. Its
  low byte is the result tag. Bit 8 selects the right input for an
  indexed result. `reader_value` and `text_parts` format the selected
  index directly. The compact `reader_join`, `reader_input` and
  `text_rows` entry points remain available to the replay harness.
  They take an eight-bit tag and 56-bit index in one word.
* `ancestor` asks the adapter for one parent at a time. A negative
  result rejects the mount and zero accepts it. Positive results
  are one-based node IDs. The caller retains the plan and lends the
  next parent and arm facts. A walk longer than the plan is refused.

### Cold plan and source requests

The web plan lends checked expression, slot and region references.
`code` walks the expression ordinals, including the surface arguments
whose origin is the first binding. `verdict` requests classification
once. `hand` forwards the original handle to a wrapper. The plan owner
stores the returned value in its existing generation's cell. `origin`
selects the node, binding, handler, region or declaration lookup and
the fallback on a miss. The source map owns file and range resolution.

The cold cursor has five u32 words holding node, arm, suspended kind,
ordinal and steps visited. `guard` accepts parent pairs and six-word
arm rows and returns a subject handle, zero on completion, -1 for a
known absent path or -3 for invalid state. Reply 5 starts the walk.
Replies 0 to 4 represent an unknown value, false, true, none and some.
The traversal budget comes from both table lengths. It spans requests.
`cache` issues one-based value handles and prevents double publication.
Its -1 requests a derive, -2 reports an unavailable read and -3 rejects
a bad operation. Empty and unknown results never establish absence.

The second K library uses the unchanged core-eval module roster under
vendor/engine/core-eval. The build removes the base export annotations
as in the upstream join. `ce_lower`, `ce_drive` and `ce_rebase` own
bytecode, evaluation and frame growth. `request` accepts strings, slots
and derives in a pure scope. `value` reads the completed tag. The adapter
lends buffers, resolves requested plan rows and transports wire bytes
without constructing a Rust evaluator Value. Neither a route object
nor a change to the engine's private route fields is required.

### Report storage

`index` compacts the masks and returns the prefix length of the report.
Each row requests its site’s tag, test ID and range. `complete` accepts
the five range words and three lengths per site. The same five-word
rows supply the readonly iterator, union and JSON writer. The reporter
has no Rust label arrays or derived serializer. Base quote emits JSON.
The Rust publisher needs a Value, so `token` uses base pull and unquote
to drive a generic Value sink. The cursor has 135 words and lives for
one document. Fields, UTF-8 validity and numbers come from K.

## Limits and evidence

The adapter still exposes Rust's plan, source map, projection and active
instruction walks. It stores the K results as the Rust API requires
(including Rc, OnceCell, BTreeMap and serde_json::Value). Sibling owners
provide lowered events, node and region facts, the structural hook mask
and shared activation. These interfaces and the allocation cost of
transport matter when measuring an integrated web publication. The
control logic does not replace the rest of the web crate. See NOTES.md.

The 90 cases have two routes to K. The web tests use the traced adapter
in 86 cases. The other four run an independent engine or kernel oracle.
The harness sends those inputs through K-produced scripts in a Node
test double and the vendored K range kernel. See research.md for the
scope of that comparison. The group checks and the full Cargo result
are recorded separately. The group remains experimental.

### Scaffolding

The 1,776 production K lines exclude vendor files. Under oracle, adapter/
contains 881 Rust and 70 Python lines. The harvesting and adapter paths
share 288 Rust lines in plan.rs and inputs.rs. The remaining 3,552 top-level
Rust, C, Python, JavaScript, shell and private K test lines are harness code. No
generated binding, test double, vector, dependency or harness contributes
to the six source-file counts.

To repeat the combined build separately, set TMPDIR to a fresh scratch
directory and run `python3 -B oracle/joined.py` from here. The default
checks embed, events and controls. The order file stages base JSON
before any group can resolve json.lsrk to the markdown helper. When
events brings in active and shared, the driver includes hooks for
active's cold predicates. Four lowered event rows also exercise
eight listener outcomes across ordinary and text fields. Append `all`
for every landed web group or `available` for the roster that excludes
the lead's held groups. The lead fixed the images import identified
at 549c1a092f. See NOTES.md for the original dependency.
The separate 38-group diagnostic at 7ed7c602a used
`python3 -B oracle/joined.py available --without-css` with the older
hold list. The dependent suite writes two JSON reports to target/
under the checkout. The runner prepares that directory in each copy.
