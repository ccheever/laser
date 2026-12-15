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
| Active, Default | WebActive, active_new | one projection owns ordered bindings, handlers, scalar slot initializers, empty text, derive guards and controls |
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
| Replies, Default, Clone, live, sites | WebReplies, active_replies_new, active_replies_clone | plan facts retain stream descriptors, site set, reader codes and opt-in flag |
| Replies::read, actions | active_replies_read, active_replies_actions | K checks declarations and orders callbacks by name ID |
| select_reader, reads_live_markdown, enabled | active_select_reader, active_reads_live_markdown, active_replies_enabled | K owns both reader sets and tests membership |
| patch, transport, content, emit | active_replies_patch, active_replies_transport, active_replies_content, live_replies_emit | K edits DOM and request templates and emits resource-order JS plus the reader module |
| live_reader::prepare, parse, size | active_reader_prepare, active_reader_parse, active_reader_size | one instance lends input and output storage. K controls lengths, rejection and serialized bytes |
| build::main | active_build | K sequences Cargo directives and compiler requests. Host runs commands and owns OS paths |

Run `./check.sh` with RUST_TREE set to the pinned workspace and the tools,
cache and target directories from the lane environment. Use `./check.sh bench`
for the paired baseline. Scaffolding at interface freeze is zero lines.
Reader harness at first replay is 21 lines of Rust and 91 lines of Python. No adapter yet.

The reader joins the files in order through live_reader.lsrk. The adapter
provides pinned instance buffers. Its three exported pointers and lengths
are valid until the next call that mutates that buffer. A refused prepare
keeps the old input. A refused parse resets size to zero. The word workspace
is a disposable borrow even on success. The standalone reader has no imports.
