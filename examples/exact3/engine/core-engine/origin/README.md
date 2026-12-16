# Origin hooks and terminal interface

Run `./check.sh` with the environment in PORTING.md, including RUST_TREE.
Use `./check.sh k` for the committed K replay without Rust and
`./check.sh bench` for paired timings. The table specifies the target
interface. See coverage.csv for what is implemented and verified.

The engine owns its shell, one session loan, the scene, log, window and
posted queue. Origin borrows these exclusively for mutation. The plan
owner supplies immutable names and typed values. The session owns account
seals, live capabilities, actions, committed state and timer deadlines.
The hook chooses when to call these providers. The caller retains callbacks
until invoked or returned unused. A fallback is consumed only on refusal.

| Rust on CoreEngine | K | State and publication |
|---|---|---|
| new_with_accounts, new_origin | ce_new_with_accounts, ce_new_origin | Origin selects account admission. Engine constructs from development links. |
| has_app_sources, own_app_sources | ce_has_app_sources, ce_own_app_sources | Plan provides source declarations. Caller receives names. |
| session, is_open, plan | ce_session, ce_is_open, ce_plan | Read engine descriptors. |
| now_ms, set_boot_clock, lend_uncaptured_clock, wall_time | ce_now_ms, ce_set_boot_clock, ce_lend_uncaptured_clock, ce_wall_time | Timing owns the live sampler. Prefer host wall facts. |
| set_action_hook, enable_accounts, account_seal | ce_set_action_hook, ce_enable_accounts, ce_account_seal | Session retains hook and seal. |
| act_by_name, slot_by_name, derive_by_name, resource_by_name, failed_resources, push_log | ce_act_by_name, ce_slot_by_name, ce_derive_by_name, ce_resource_by_name, ce_failed_resources, ce_push_log | Resolve names against the plan and session. Route and window publication follow successful action. |
| apply_origin_writes | ce_apply_origin_writes | Origin orders rollback facts, refusal, journal and window commit. |
| clock_to | ce_clock_to | Origin retains first refusal and firing budget until final advance. |
| admits_reply, deliver_recorded | ce_admits_reply, ce_deliver_recorded | Engine admits and delivers. Origin sequences notification. |
| type_from_host, scrollable, image_nodes | ce_type_from_host, ce_scrollable, ce_image_nodes | Origin selects uncovered fields and traverses the borrowed tree. |
| replay_journal_event, scene_generation, restore_scene_generation, finish_journal_replay | ce_replay_journal_event, ce_scene_generation, ce_restore_scene_generation, ce_finish_journal_replay | Origin restores recorded generations on the new suffix. Publisher owns scene. |
| development_sites, test_identifiers | ce_development_sites, ce_test_identifiers | Inspection holds site table. Reader owns epoch and identifiers. |
| field_edit_queued, post_observation | ce_field_edit_queued, ce_post_observation | Origin checks displayed targets and privacy before queue transfer. |
| call_turn_heads, call_turns, latest_turn, call_refusal, take_ticket_visits | ce_call_turn_heads, ce_call_turns, ce_latest_turn, ce_call_refusal, ce_take_ticket_visits | Log lends suffix. Calls owner lends refusal and resets visit counter. |
| set_platform_dark, platform_dark, record_external_delivery | ce_set_platform_dark, ce_platform_dark, ce_record_external_delivery | Host retains preference. Log records one delivery. |
| take_posted_events, restore_posted_events | ce_take_posted_events, ce_restore_posted_events | Origin removes fenced events. Engine owns enqueue and capacity. |
| open_terminal, open_modals, update_terminal_surface | ce_open_terminal, ce_open_modals, ce_update_terminal_surface | Product holds terminal column. Session owns modals and sample. |
| take_revision_with_terminal | ce_take_revision_with_terminal | Origin builds one companion per issued revision. Publisher owns delta and freeze. |
| drain_terminal_commands | ce_drain_terminal_commands | Transfer selected window commands before session commands. |
| dispatch_terminal_key, close_terminal_modal_silently, dismiss_terminal_modal | ce_dispatch_terminal_key, ce_close_terminal_modal_silently, ce_dismiss_terminal_modal | Origin selects handler, modal boundary and cancel ordering. Session owns dispatch. |
| open_terminal_with_surface, refresh_terminal_sources | ce_open_terminal_with_surface, ce_refresh_terminal_sources | Seed before boot. Mark changed only after refresh. |
| reload_terminal_plan, drain_terminal_live_tickets | ce_reload_terminal_plan, ce_drain_terminal_live_tickets | Origin owns staging, retry, release and transfer. Session provides carry and live tickets. |

TerminalSurfaceSample aliases core-plan terminal_surface.Sample.
CeTerminalCompanion retains revision, open_modals and nodes. Its node map
uses CeTerminalNodeMeta. The strings row holds id, test_id, href, placeholder,
value, image_source, semantic_tag and aria_keyshortcuts in order. Flags hold
secure, role_log, aria_busy, markup_markdown, has_press, has_key,
negative_tab_index and content_bottom presence. Remaining fields map to
border_style, opacity, text_decoration_line, font_slant, white_space,
text_overflow and content_bottom. Float fields use raw bits.

## Build

The runner places all build products under CARGO_TARGET_DIR/ce-origin.
The Rust fixture runner calls the pinned engine in a private workspace,
then runs the same inputs after installing the K bindings there. The
`record` argument updates the trace from stock Rust. Normal checks demand
byte equality. The ABI is generated into scratch and excluded from counts.

## Current ownership

The eight production files contain 1,032 K lines before shared and vendored
dependencies. They supply 57 public method counterparts plus internal
operations. K owns timer cutoff and retry decisions, refusal order, field
selection, journal spans, queue filtering, in-place geometry and
parent lookup, preorder traversal with active path links, and the pending
field edit scan. It sorts and packs the typed companion catalogue, looks
up prior metadata, selects modal actions, emits command names and controls
both candidate slots and one-shot publication for reload. The shared engine
provides the shell, queue and suffix contract. Both the standalone and
combined installers attach the same K shell to the live engine. The API retains the actual payloads. Its
generated K library also builds with RUST_TREE pointing to an absent
directory.

The journal writer passes each Turn through the shared CeTurnStore
and the data group's append operation. The API supplies initialized
space and a contiguous payload loan. K assigns relative handles,
maintains the absolute watermark, compacts after ce_turn_discard and
selects the public spans. The lead state transform also checks the
watermark when releasing diagnostics. There is one payload drain.

Companion methods borrow the engine shell for reader and queue access.
The reload transition uses ce_shell_open for a successful projection
and ce_shell_exchange_closed for a failed projection's pending layout.
The Open record reaches ce_request_data through the engine journal
sink. Operation 11 selects the work_events callback or an empty result.
The standalone join uses the lead's publication_link.py to stage
ce_publication_new for shared/services.lsrk.

All source rows remain partial. Rust constructs the actual engine and
sibling, executes session transactions and routing, retains callbacks,
reads and publishes typed scenes, projects to API maps and strings, and
formats or transfers typed errors. Accessors that select an opaque value
do not establish ownership of it. The bridge replaces the public methods
in a scratch tree, leaving the original tests in place. It still has
substantial Rust work. Never count the adapter as ported code.

## Bounds and storage

Mounted traversal uses a K stack of root and child keys and one path
link per live row. Stale keys consume a stack entry. A completed branch
releases its path links. A repeated key can therefore emit more output
than there are rows. The caller grows the output on short writes and
retries up to the u32 slice maximum. Cycles, invalid child spans and
unordered or duplicate slots are malformed reader data. K discards
both arenas at return. Geometry stores bucket heads and links inside
the borrowed rows, with no fallible scratch allocation.

K reads UTF-8 windows for the companion catalogue. The bridge preserves
presence on every window and appends the pieces that K publishes.
Oversized role tokens use overlapping windows and non-space guards on
artificial edges. Canonical URL and action comparisons skip a window
only after K reports equality. Public errors retain the prefix and
suffix emitted by K once across all windows. The generator forces
small windows to exercise these paths. Typed row counts, edge arrays
and output counts must still fit a u32 slice.

## Evidence

Run `./check.sh` for Lean, both targets, generated comparisons, stock
capture, K replay, seeded faults and the adapter suites. A reproduced
stock contract build failure leaves the overall evidence false and records
the passing rungs separately. Other unexpected failures exit nonzero.
For the external fixture error the runner executes the lead's generator
in both disposable trees and compares case names, counts and fixture
bytes by hash. These diagnostic runs do not earn rung 3.

For a changed implementation or replay, run e.g.
`python3 -B oracle/sweep.py mounted.lsrk` in the same environment.
The fast command selects fixed Wasm cases by transitive function
references. Survivors face the full Wasm replay. The driver writes
40-fault tables and SHA-256 manifests to oracle/mutations. The ordinary
check verifies their inputs and runs 40 targeted changes against
passing focused programs, requiring a named failing K test each time.
Four pre-audit tables are marked historical. See AUDIT-RESPONSE.md
for provenance and mutation-survivors.tsv for equivalent changes.

The stock and adapted engines must match on the captured fixture and
boundary observations, including a separate native observation test.
The supplemental target also exercises 512 generated append and forget
cycles, a terminal without a data provider and a press that measures a
published view and issues a scheme command. The proof checks 13 shared
and 23 secondary calls. The internal K open-carry refusal carries a
temporary tag in that build. The outer binding consumes it before the
adapter sees the action. The three audit bypasses must each fail.
A disposable instrumented build checks each public method by switching
its body back to Rust. The expected failure names the missing K call
after a successful binding return. Another 30 early returns must alter
a trace or fail a fixture assertion without using that instrumentation
as the reason for failure. The generated numerical and text checks use
Rust reference expressions and original constants or predicates. They
are distinct from the calls to the unmodified engine.

The oracle has 1,042 Rust lines for capture, generated comparisons and
timing, 599 Python lines for build and replay, 16 JavaScript lines for
the empty-reader probe and 779 K test lines plus
generated cases. The adapter directory has 1,862 Rust lines and 282
Python lines, including the negative controls. These figures exclude the
shell entry, dependency copies, generated bindings, data, the optional
66-line traversal reproducer and the shared lead runner.

For the numerical comparison every finite result, signed zero, subnormal
and infinity is compared by bits. Both NaN results must be NaN under
WORKAROUNDS.md R4. Raw paint and style fields compare all bits including
NaN payloads. See research.md for the two arithmetic NaN payload differences
found in an additional strict comparison.
