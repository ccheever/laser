# Active web pages

This is the active group of [the web experiment](../PLAN.md). The table fixes the
interface before implementation. [Coverage](coverage.csv) records which parts run.
All K names below have prefix `web_`. The caller pins one plan generation for a
synchronous call. K owns each draft and its ordered deltas. Census alone applies
accepted records and refusals. On a failed write discard scratch and retry with
more space only for -1. Never reuse an index with a different generation.

| Rust item | K counterpart | Owner and lifetime |
|---|---|---|
| active::events | events group | event descriptions and runtime bytes |
| Active, Default | WebActiveStore, binding, handler, control, literal, project | one projection owns ordered bindings, handlers, scalar slot initializers, empty text, derive guards and controls |
| Active::node | active_node | active inserts admitted rows and reports markup and errors to census |
| Active::script | active_script | active selects reachable state and emits one script, projection takes the result |
| admits_text_plan, form | active_admits_text_plan, active_form | disposable probe, facts retains the direct form decision |
| numeric, in_region | active_numeric, active_in_region | read-only plan types and parent chain |
| walk, access | active_walk, active_access | per-call stack, visited code ranges, ordered instructions and unique operands |
| handler_codes, resource_inputs | active_handler_codes, active_resource_inputs | ordered plan code references |
| reached, writable | active_reached, active_writable | active computes slot sets, facts retains writable |
| depends, changing_regions, reads_state | active_depends, active_changing_regions, active_reads_state | filters over visited loads and immutable slot facts |
| auth::lower | active_auth_lower | K appends interned strings, fetches and header ranges to the draft plan once |
| declared, refusal | active_auth_declared, active_auth_refusal | read-only fetch names and publication constraints, first diagnostic |
| factory, seen, reply_fields | active_auth_factory, active_auth_seen, active_auth_reply_fields | K owns JS wrapping and template checks |
| runtime | active_auth_runtime | K prepares account script and applies ordered edits to activation |
| Replies, Default, Clone, live, sites | WebReplyStore, save, restore, rows, count, contains | plan facts retain stream descriptors, site set, reader codes and opt-in flag |
| Replies::read, actions | active_replies_read, active_replies_actions | K checks declarations and orders callbacks by name ID |
| select_reader, reads_live_markdown, enabled | WebReplyStore.select, WebReplyStore.reads, active_replies_enabled | K owns both reader sets and tests membership |
| patch, transport, content, emit | active_replies_patch, active_replies_transport, active_replies_content, live_replies_emit | K edits DOM and request templates and emits resource-order JS plus the reader module |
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
It supplies Cargo environment values and handles OS startup errors.

* Accounts use numeric plan rows, string ends and caller-owned output
  capacity. K computes new row contents, refusal order and template bytes.
  The plan owner applies accepted rows. Contract supplies WebAuth and the
  resource owner supplies quoted strings. An error discards the private
  draft, including previously successful edits.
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
reference vectors, checks both Lean targets, builds both libraries,
replays the three test arms and Wasm, measures the reader and account
scripts, runs the original suites offline and samples mutations. It
writes evidence.json and returns nonzero on a failing suite. The build
cache and copied sources live under CARGO_TARGET_DIR/web_active.

For separate runs, `./check.sh verify` uses the recorded publication
vectors. `./check.sh integrate` harvests the originals and runs the four
assigned test files including the opt-in publisher. `./check.sh bench`
rebuilds the two paired measurements. `./check.sh sweep` runs the sampled
mutation audit. `./check.sh report` combines the latest focused receipt
with separately saved integration.json, controls.json and sweep.tsv.
The record modes are for explicit fixture maintenance only. An ordinary
check never updates the expected Rust answers.

## Scaffolding

The files under oracle/adapter contain 809 lines including the 24-line
Wasm shim. The remaining harness includes the scratch module editing in
oracle/active.py, the private Rust tests, compilation and result collection,
timing code, Wasm probes and K ownership tests. Source totals are below.
Generated bindings, vector files, receipts and the copied original bodies
are excluded. Neither the adapter nor the harness counts as ported code.

The harness has 1721 lines, including 764 Python, 385 Rust,
145 JavaScript and 427 K. The check.sh launcher adds 13 lines.
