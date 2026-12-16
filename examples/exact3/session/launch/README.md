# Session launch

The interface below covers the launch group in [PLAN](../PLAN.md).
Names describe target entry points. [Coverage](coverage.csv) distinguishes
implemented paths from planned ones. The Rust checkout stays unchanged.

| Rust item | K entry or shared descriptor | State owner and transfer |
|---|---|---|
| start, embed, start_with, start_for | ses_start_for | Begun selects the app, prepares before claiming and hands the live listener to accept only after ready. |
| Started::{New,Attached}, Handle | SesStarted, SesHandle | A new handle owns the actor and accept threads and a sender. Attached owns none. |
| Handle::join, Handle::check_host_journal | ses_launch_join, ses_launch_journal | Handle consumes threads in order. A journal check owns one reply channel and discloses no entry. |
| Verifier, Launch | SesVerifyCall, SesCarriers | Jobs and carriers retain callback registrations. The platform invokes them. |
| copy_app | ses_launch_copy | One traversal owns source and destination paths. Skip .exact directories only. |
| Resolved::{state,state_schema,screen,resolved,style_trace} and CoreEngine implementation | ses_launch_read | The engine lends snapshots. Style owns tracing. Reads leave the checkpoint unchanged. |
| resolved | ses_launch_resolved | Launch reads light colour or first two child frames and owns the formatted answer. |
| Carries::{take_calls,dispatch_type,replay_event,replay_clock_step,finish_journal_replay,scene_generation,restore_scene_generation,deliver_recorded} and CoreEngine implementation | ses_launch_engine | Engine owns generation and event effects. Resident saves each admitted reply before transfer. |
| Carries::{collected,fixed,end} | ses_launch_origin | Origin retains writer and pending edits until end. Ordinary engines have no writer. |
| Carries::{from_session,replay_design_token} and CoreEngine implementation | ses_launch_rebuild | A compile session keeps overlays. Only the resident publishes the candidate. |
| close, after_close | ses_close, ses_after_close | Client owns one request. Launch selects the end report, gives run errors priority and publishes ordered warnings or one failure. |
| core_engine_for, core_engine_for_capture, core_engine_for_capture_session | ses_launch_maker | The maker keeps the app entry and session identity across reopen. Capture errors retain host attribution. |
| core_engine, calling, session_identity | ses_launch_identity, ses_launch_session_identity | Launch hashes raw path bytes. The platform supplies PID and time for private captures. |
| start_app, start_app_verifying, start_app_with_data | ses_start_app, ses_start_app_verifying, ses_start_app_with_data | Launch selects a single startup and verifier. Only a collection receives data storage. |
| startup::start_chosen, SuitePlan, AppPlan, start_process_app, app_calls | ses_start_chosen, SesAppPlan, ses_start_process, ses_app_calls | Suite caches an ordinary plan and source map only. A collection is freshly prepared. Transfer on dispatch, signal ready once. |
| api, authored, cli, client, edit, request_json, test_driver | session/api and the commands, transport, editing, checks and driver groups | Re-exports retain provider ownership. |
| DevelopmentLocations, Provenance, Hosts | SesLocations, SesSources, SesHeld | Sources retains provenance. Hosting owns running hosts. |
| built_carrier, AppCarriers, CarrierChannel, CarrierStarts, Carrying, Starts | ses_built_carrier, SesCarriers, SesCarrier, SesStartCounter, SesCarrying, SesLaunch | Carriers owns generation, mailbox and process registration. |
| default_dir, id, socket | transport directory operations | Transport owns canonical paths. Launch owns the claimed socket through teardown. |

The internal actor entry is ses_serve. It holds one inbox, attached
read halves, waiting conditions and held results until delivery or shutdown.
Workers finish before the final inbox drain. The actor ends the engine,
removes the socket, replies and bounds the flush before exit.

Run ./check.sh with the environment in PORTING.md. The intended timing
baseline pairs optimized Rust and K on a repeated digest of identical
session bytes, checking each output, alternating first position and
recording process peak memory. This excludes compilation and socket I/O.
