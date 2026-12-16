# Active web pages

This is the active group of [the web experiment](../PLAN.md). The table fixes the
interface before implementation. [Coverage](coverage.csv) records which parts run.
K functions below omit the `web_` prefix. Owner methods use their generated names. The caller pins one plan generation for a
synchronous call. K owns each draft and its ordered deltas. Census alone applies
accepted records and refusals. On a failed write discard scratch and retry with
more space only for -1. Never reuse an index with a different generation.

| Rust item | K counterpart | Owner and lifetime |
|---|---|---|
| active::events | events group | event descriptions and runtime bytes |
| Active, Default | WebActiveStore, binding, handler, control, literal, project | K owns ordered binding and handler indexes, slot initializers, empty text and controls. Lowering retains expressions and derive guard objects |
| Active::node | active_node | active inserts admitted rows and reports markup and errors to census |
| Active::script | WebActiveStore.project, active_script, active_render, active_control_script, active_finite | K selects reachable state and emits fragments. The adapter invokes the shared writers |
| admits_text_plan, form | active_admits_text_plan, active_form | disposable probe, facts retains the direct form decision |
| numeric, in_region | active_numeric, active_in_region | read-only plan types and parent chain |
| walk, access | active_walk modes 0 and 1 | per-call stack, visited code ranges, ordered instructions and unique operands |
| handler_codes, resource_inputs | active_handler_codes, active_resource_inputs | ordered plan code references |
| reached, writable | active_walk modes 2 and 1 | Rust supplies plan roots and facts retains writable |
| depends, changing_regions, reads_state | active_depends, active_changing_regions, active_reads_state | filters over visited loads and immutable slot facts |
| auth::lower | active_auth_lower, active_auth_resolve, active_auth_commit | K appends interned strings, fetches and header ranges to the draft plan once |
| declared, refusal | active_auth_declared, active_auth_refusal | read-only fetch names and publication constraints, first diagnostic |
| factory, seen, reply_fields | active_auth_factory, active_auth_seen, active_auth_reply_fields | K owns JS wrapping and template checks |
| runtime | active_auth_runtime | K prepares account script and applies ordered edits to activation |
| Replies, Default, Clone, live, sites | WebReplyStore, save, restore, rows, count, contains | plan facts retain stream descriptors, site set, reader codes and opt-in flag |
| Replies::read, actions | active_replies_read, active_reply_candidates, WebReplyStore.commit, active_replies_actions | K checks declarations and orders callbacks by name ID |
| select_reader, reads_live_markdown, enabled | WebReplyStore.select, WebReplyStore.reads, active_replies_enabled | K owns both reader sets and tests membership |
| patch, transport, content, emit | active_replies_patch, active_replies_transport, active_reply_text, live_replies_emit | K edits DOM and request templates and emits resource-order JS plus the reader module |
| live_reader::prepare, parse, size | active_reader_prepare, active_reader_parse, active_reader_size | one instance lends input and output storage. K controls lengths, rejection and serialized bytes |
| build::main | active_build | K sequences Cargo directives and compiler requests. Host runs commands and owns OS paths |


## Implemented boundary

The table above is the planned public interface. [The ledger](coverage.csv)
is authoritative for implementation. The reader is a standalone Wasm module
with no imports. Its instance lends buffers to K. Prepare retains the previous
input on refusal, clears regrowth and returns a pointer valid until the next
write. Parse validates and serializes Markdown pieces. Failure clears the
reported size. K needs no Rust source for either production build.

For publication, the standalone unit joins the exact functions used from
events, hooks, draw, timers and bindings. The wider graph includes those modules
once. WebRequest and WebCompletion come from the lead's types.lsrk.
Build mode zero requests the reference compilation for comparison. Mode
one requests the K reader. The host resolves paths and executes commands.
It supplies Cargo environment values, OS paths and the Debug representation
of a spawn error. K selects the failure, emits its full text and includes
the supplied OS detail. The test harness compares the text with the panic
of the unmodified script for both spawns and both unsuccessful exits.

* Accounts use numeric plan rows, string ends and caller-owned output
  capacity. K computes new row contents, refusal order and template bytes.
  The plan owner applies accepted rows. Contract supplies WebAuth and the
  resource owner supplies quoted strings. K resolves the local strings
  against one existing string at a time using its full length. The adapter
  no longer flattens the plan's entire string table into one u32 slice.
  When an edit fails, the activation keeps all earlier successful edits.
  The scripts and activation still need to fit individual u32 slices.
* Live replies use a WebReplyStore instance. It owns typed stream rows
  keyed by name, wide site IDs and a unique set of packed Code values.
  K checks fetches, resolves and validates callbacks in declaration
  order, copies snapshots for cloning, schedules jobs by current resource
  order and renders both runtime scripts. Rust lends the typed Contract
  manifest and plan, supplies a temporary transfer buffer, projects the
  live flag into plan facts and invokes Census::action_expression.
* Active retains ordered keys and typed dependency rows in WebActiveStore.
  K selects live bindings, reached slots, controls and delivery targets.
  The store owns slot and control bytes and lends ordered projections.
  Rust holds lowered Expr and Stage objects behind instance-local handles
  and calls the control and census providers. K renders control setup,
  labels, statements and finite checks. Active still needs the shared
  interfaces in [NOTES.md](NOTES.md) to publish a page by itself.
* The adapter runs only on a disposable copy. All assigned Rust test
  bodies remain byte-identical. Unported Rust stays visible in the
  active module. The experiment leaves the shipping publisher unchanged.

## Checks

Source the lane environment and export RUST_TREE pointing to the pinned
Rust workspace. Run `./check.sh` from this directory. It harvests fresh
reference vectors, checks both Lean targets, builds both libraries
and the two native owners, then replays the three test arms and Wasm.
It measures the reader, account scripts and page index, runs the original
suites offline and checks mutation receipts. A recorded sample includes the compiler pin and
digests of its source, tests and individual outcomes. A missing or
changed sample runs kmutate again. To force a fresh sweep, run
`./check.sh sweep` in a disposable copy without sweep.json.
The full check writes evidence.json. Assigned cases and the focused
design probe must pass. For web and its dependent the check runs the
stock tests on the same host first. It rejects a new failure name, a
moved panic, missing tests, changed inventory or an abnormal exit. Raw
Cargo results stay in integration.json. A pass means the adapter added
no observed failure. Shared failures still block rung 3. The build cache
and copied sources live under CARGO_TARGET_DIR/web_active.

For separate runs, `./check.sh verify` builds the K units and replays
committed vectors without a Rust tree. `./check.sh integrate` harvests the originals and runs the four
assigned test files including the opt-in publisher. `./check.sh bench`
rebuilds reader and account timings. The full and integrate modes also
measure the page index. `./check.sh sweep` checks the sampled mutations.
`./check.sh report` combines the latest focused receipt
with separately saved integration.json, controls.json and sweep.tsv.
The record modes are for explicit fixture maintenance only. An ordinary
check never updates the expected Rust answers.

## Ownership checks

The private Rust oracle adds tests to scratch copies of the original
module. It compares generated page scripts and reply results against
the linked build before running the original tests. The loader checks
the four assigned test files against the pin. The generated binding
probe records successful calls and compares them with oracle/calls.tsv,
oracle/reply-calls.tsv and oracle/auth-calls.tsv. Four owner controls
substitute equivalent Rust answers. Each of the eight auth functions
runs with its stock body substituted in a separate branch of the same
test executable. The answers must stay identical and the corresponding
calls must disappear. A second challenge changes valid K results after
each call and requires an observable difference. The three reader exports
get individual stock substitutions in a test-only Wasm instance. The
build check requires a trace for both modes, checks the module in Cargo's
output directory and finds the same bytes in the emitted page script.
The normal check never refreshes expectations.

The reader reserves 16 MiB of scratch per instance plus input, output
and other linear memory. See wasm-baseline.json for both module sizes,
initial memory and memory after the workload. The maximum is tested in
the native differential and through the small Wasm shim. Markdown's
finite scale factors are compared by bits. These entries have no
platform transcendental functions or arithmetic NaN results.

The two small programs in repro demonstrate the remaining host loan
limitations. They are excluded from the production order. The imported
record declarations in state are staged beside each owner. The lead
join supplies the same declarations once in its combined module.

## Scaffolding

The adapter and oracle are supporting test code. Their sources, generated
bindings, fixtures, receipts and copied original bodies are excluded from
ported lines. The audited files and the individual controls are detailed
in [the audit response](AUDIT-RESPONSE.md).

The adapter has 972 lines (946 Rust and 26 C). Oracle sources outside
the adapter total 3,620 lines (1,526 Python, 1,170 Rust, 751 K and
173 JavaScript). The shell launcher adds 14 lines.
