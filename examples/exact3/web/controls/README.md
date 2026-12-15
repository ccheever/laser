# Static web controls

This group implements the control policy between events and hooks. See
[the integration plan](../PLAN.md) and [coverage](coverage.csv) for the
scope of each claim. The table specifies the intended boundary, including
items still in Rust. K entry points have the prefix `web_control_`.

| Rust item | K counterpart | State and lifetime |
|---|---|---|
| admission::Decision {class, awaited, clause} | WebDecision, decision | Immutable rule strings indexed by the classification owner |
| Admission {decision, interactive, fields, frozen}, for_plan, location | WebAdmission, admit, source | Document owns the verdict, first cause and ordered site maps. Projection borrows them |
| hand, outside | hand, outside | Wrapper takes a reference once, document retains the original |
| writer, absent, mark, notes | writer, absent, mark, notes | Build supplies writer availability. K owns refusal, result prefix and ordered diagnostic bytes |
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
