# Hostless game scenarios in Laser K

Experimental port of exact-game-scenario at fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The table is the interface plan. [Coverage](coverage.csv) distinguishes delivered
operations from planned ones. K uses u32 for indices and lengths, u64 for
ticks, byte totals, hashes and cursors. Text crosses as validated UTF-8 bytes.
A record reference in this table denotes the same named fields and alternatives
as the Rust item, with spans for variable data and indices for opaque payloads.
The public modules feedback, shrink, sweep and why and the lib.rs reexports
share this interface. No independent copy of game types is permitted.

| Rust surface, including inherent methods | K counterpart | Publication and lifetime |
|---|---|---|
| Scenario named, new, renderer, prove_scratch, inject, step, expect, line, run | ScScenario, sc_run | Builder freezes the start, name, renderer token, flags and ordered lines. One runner owns progress, journal and samples, stops on failure, releases temporary views and publishes the stopping save. |
| ScenarioFault | ScFault | Debug caller selects one injected fault, never saved. |
| Condition new, name and ConditionValue new | ScCondition, ScConditionValue | Builder stores name and callback index. Host supplies each read-only observation. |
| JournalRange, BudgetKind (Display), Budget | ScRange, ScBudget | Observer borrows tick samples and journal, never advances. |
| LookTarget instance, instance_parts, Display and Look entity, inside_view, inside_safe_area, at_least | ScTarget, ScLook | Builder owns key bytes, query reads renderer results. |
| Pin, RollbackInput new | ScPin, ScRollbackInput | Builder owns expected save and dated event. Runner owns speculative captures until restore, publishes confirmed output once. |
| Step press, release, hold, pointer, message, axis, advance, wait, checkpoint_restore, rollback, rollback_with, save_load, record_replay | ScStep, sc_step | Each step owns input payloads. Runner charges only ticks advanced, collects even after a failed advance. |
| Expect world, cue, message, look, budget, pin and Line | ScExpect, ScLine, sc_observe | Scenario stores expectations. Observer publishes one verdict and optional pin per line. |
| Anchor and ViewStart new, safe_area, anchor | ScAnchor, ScView, sc_pointer | Start holds sizes, scale, insets and ordered named rectangles. |
| PersonSettings, From for Settings | ScSettings | Start stores preferences. Runner supplies proof settings. |
| PlayerStart new, from_bindings | ScPlayer, sc_actions | Player owns sorted unique names. Bindings are borrowed. |
| Origin and Start new, save, save_with, capsule, view, player, settings | ScOrigin, ScStart | Start owns argument, save, content or capsule bytes and views and players. Sim and renderer own their resources. |
| Status, LineReport new, Summary new | ScStatus, ScLineReport, ScSummary, sc_count | Report owns text, counts and ordered lines. |
| PinEvidence new, PinReport new | ScEvidence, ScPinReport | Host supplies profile and target. Report retains hashes and evidence. |
| RunOutcome opened, refused, refusal and JournalEntry message, cue, tick | ScOutcome, ScEntry | Report retains refusal and delivered values in delivery order. |
| Report opened, refused, name, lines, outcome, journal, bytes, passed, assert, Display | ScReport, sc_passed, sc_format | Report owner publishes bytes, caller asserts and drops. First failure precedes header unless opening was refused. |
| DriveInput, DrivePin, DriveHash and Drive encode, Scenario drive | ScInput, ScDrivePin, ScHash, ScDrive, sc_plan | Plan accumulates enqueue ticks and per-pin input prefixes. Codec owns output bytes. |
| History ALL, name, named | sc_history, sc_history_name | Static tags in order 0 uninterrupted, 1 loaded, 2 restarted. Unknown is a value. |
| drive, drive_history, drive_history_with, drive_from_save | sc_drive | One continuation owns next input and pin indices, requests start, load, simulation and hash, discards first restarted run. |
| drive_command, drive_program | sc_command, sc_print_pin | Command chooses operation and formats pins. Host owns OS strings, file operations, streams and exit. |
| DriveBuffer new, history, input, run and drive_exports! | sc_buffer, sc_pack | Buffer retains input, pins and last refusal until release. Host exports exact_scenario_drive_{buffer,release,history,input,run,pins,refusal,refusal_len} and owns pointer loans. |
| FeedbackChannel, EventCoverage, UnansweredEvent, FeedbackCoverage default, new, record_event, record_event_for, record_response, record_response_for, report, check | ScFeedback, sc_feedback, sc_missing | Log retains causes, event strings and responses. Ordered report deduplicates channels. Policy gaps preserve required order. |
| ScheduledInput, ShrinkReport, shrink_schedule | ScShrink, sc_shrink | Shrinker owns stable permutation, proposals and evaluation budget. Each probe borrows a fresh fork, only failures replace the best schedule. |
| FeelTrace capture, FeelTarget error, satisfied, SweepOutcome, sweep_forks, sweep_forks_parallel | ScTrace, sc_trace, sc_error, sc_satisfied, sc_rank | Worker owns child and samples. Parent merges by total error then candidate order. Host supplies threads and game callbacks. |
| ClipEdges, VisibilityVerdict, why_invisible | ScVisibility, sc_why | Borrow renderer rows, return selected and covering indices, clipping flags, area or depth delta. |
| Example Count, Counter Game implementation, scenario_drive_len, scenario_drive_byte | sc_counter, sc_example | Fixture owns one counter, requests encoded drive and lends bytes to host. |

On ordinary refusal the caller receives a value with the committed prefix.
On a trap discard unpublished storage and treat the last charge as unknown.
See LLP 0041#parallel-handoff and LLP 0041.004#one-decision-before-verification.
The integration target is the scenario suite plus exact-game-save-check.
The named baseline is history parsing on a fixed mix of successes, prefixes
and unknown words, alternating optimized calls and comparing checksums.
Record raw times and memory, with no adoption decision on this shared machine.
