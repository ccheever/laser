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

The eight production files contain 937 K lines before shared and vendored
dependencies. They supply 57 public method counterparts plus internal
operations. K owns timer cutoff and retry decisions, refusal order, field
selection, journal spans, queue filtering, geometry scratch allocation and
parent lookup, preorder traversal with a visited set, and the pending
field edit scan. It sorts and packs the typed companion catalogue, looks
up prior metadata, selects modal actions, emits command names and controls
both candidate slots and one-shot publication for reload. The shared engine
provides the shell, queue and suffix contract. The standalone Rust bridge
lends the current shell fields and typed payloads. Its generated K library
also builds with RUST_TREE pointing to an absent directory.

All source rows remain partial. Rust constructs the actual engine and
sibling, executes session transactions and routing, retains callbacks,
reads and publishes typed scenes, projects to API maps and strings, and
formats or transfers typed errors. Accessors that select an opaque value
do not establish ownership of it. The bridge replaces the public methods
in a scratch tree, leaving the original tests in place. It still has
substantial Rust work. Never count the adapter as ported code.

## Evidence

Run `./check.sh` for Lean, both targets, generated comparisons, stock
capture, K replay, seeded faults and the adapter suites. A reproduced
stock contract build failure leaves the overall evidence false and records
the passing rungs separately. Other unexpected failures exit nonzero.
Use `python3 -B oracle/sweep.py` from here for the longer mutation audit.
This runs kmutate on each implementation with the same replay cases on
Wasm. The resulting tables go under CARGO_TARGET_DIR/ce-origin/mutations.
The ordinary driver also requires actual test failures for 31 specific
faults on the three-arm runner. The tables in oracle/mutations ran on
compiler 3214567e49a7. The retained tables for access, origin_hooks and
terminal_reload have unchanged implementations, vectors and direct test
cases. The other five tables are new. See mutation-survivors.tsv for
the equivalent staging comparison.

The stock and adapted engines must match on the captured fixture and
boundary observations, including a separate native observation test.
A disposable instrumented build checks each public method by switching
its body back to Rust. The expected failure names the missing K call
after a successful binding return. Another 30 early returns must alter
a trace or fail a fixture assertion without using that instrumentation
as the reason for failure. The generated numerical and text checks use
Rust reference expressions and original constants or predicates. They
are distinct from the calls to the unmodified engine.

The oracle has 910 Rust lines for capture, generated comparisons and
timing, 412 Python lines for build and replay, and 630 K test lines plus
generated cases. The adapter directory has 1,699 Rust lines and 157
Python lines, including the negative controls. These figures exclude the
shell entry, dependency copies, generated bindings, data and the shared
lead runner.

For the numerical comparison every finite result, signed zero, subnormal
and infinity is compared by bits. Both NaN results must be NaN under
WORKAROUNDS.md R4. Raw paint and style fields compare all bits including
NaN payloads. See research.md for the two arithmetic NaN payload differences
found in an additional strict comparison.
