# exact-session in Laser K

This is an experimental, incremental port. The table defines the target
interface. The per-group coverage tables and their evidence track implementation. Rust still runs the resident and the
unported groups. See [PLAN](PLAN.md) for lifetimes, effects and failure.
[SEAMS.tsv](SEAMS.tsv) records the affected files and adoption.
[EXPORTS.md](EXPORTS.md) describes the stable K interface, and
[LEAD-NOTES.md](LEAD-NOTES.md) maps it to the waiting Rust calls.
[NEEDS.md](NEEDS.md) lists requests to other crate owners.

The [commands writer](commands/README.md) owns CLI coverage.
[Editing](editing/README.md) has reached rung 2. All 18 groups have
implementation directories.

## Public interface

The prefix in the second column applies to each method listed in the
first, with its Rust spelling. Braces include every listed variant or
field. Same-name reexports share the defining entry. All callback values
are registered per session. A synchronous read borrows for one call.

| Rust public item | K counterpart | State owner |
|---|---|---|
| api, Hosts | session/api sa_*, session/host host_* | API owns wire schema, host registry owns launches |
| Verifier, Launch | SesRequest with verifier or launch slot | launch retains callback through join |
| copy_app | ses_copy_app | launch owns traversal and cleanup |
| Resolved::{state,state_schema,screen,resolved,style_trace} | ses_resolved_* | engine holds current scene and schema |
| resolved | ses_resolved | caller lends scene |
| Carries::{take_calls,dispatch_type,replay_event,replay_clock_step,finish_journal_replay,scene_generation,restore_scene_generation,deliver_recorded,collected,fixed,from_session,replay_design_token,end} | ses_carries_* | engine owns release queue, resident records admissions |
| DevelopmentLocations, Provenance::{detail,declared,place,mounted,mounted_at,enclosing_callers,development_locations,plain_mounts,scene,selection_scene,located,excluded} | SesLocations, ses_* | engine owns development tables and mounts |
| Started::{New,Attached}, Handle::{join,check_host_journal} | SesStarted, SesHandle, ses_handle_* | launch owns threads and inbox until joined |
| start, embed, start_with, start_for, start_app, start_app_verifying, start_app_with_data, close, after_close | ses_* | launch owns readiness, listener, close and final flush |
| core_engine_for, session_identity, core_engine_for_capture, core_engine_for_capture_session, core_engine, calling | ses_* | launch owns construction inputs, transfers engine to resident |
| default_dir, id, socket | ses_* | transport publishes paths or I/O errors |
| Carrying, Starts, built_carrier | SesRequest factory and command slots, ses_built_carrier | carriers hold factory through retirement |
| AppCarriers::{from,with_module,with_collection_module} | SesCarriers, ses_carriers_* | carriers retain process and optional module and collection links |
| CarrierStarts::{default,counting,count} | starts slot, ses_starts_* | channel counts successful debug starts |
| CarrierChannel::{new,with_starts,waking,set_wake,session_owned,begin_pump,arm,ask,cancel,is_pending,receive,retire,start_app_with} | SesCarrier, ses_carrier_* | channel owns notices, generation and pending calls |
| authored::design_path, Sources::{read,name_at,root,app_design,local_imports,revision,publication_contract_revision,accept,check_files_except,verify,text,identity,mounted_identity,resolve} | ses_design_path, SesSources, ses_sources_* | sources owns accepted texts and revisions |
| authored::Shift::{range,new,apply,revert} | SesShift, ses_shift_* | selection history holds reversible shifts |
| client::Client::{connect,over,call,checkpoint,refusals,outstanding} | SesClient, ses_client_* | connection owns framing, checkpoint and refusals |
| Client as Engine::{Capability,info,post,run,sync,deliver,take_work,take_cancelled,resize,refuse,acknowledge,take_revision,open,url,turns} | SesCapability, ses_client_* | client projects engine replies without retaining engine state |
| cli::{authored_test,open,press,type_text,scroll,clock,clock_time,back,show,requests,answer,wait,inspect,set_token,set_style,undo,reopen,style,close,turns_recorded,why,leases,verify,handles} | ses_cli_* | commands own operation and response until printed |
| cli::{lookup,provenance,select,deselect,checkpoint,studio} | ses_* | inspect borrows one publication |
| edit::Refusal::{Type,Target,TargetAt,Compile,Expectation,message,diagnostic}, no_selection | SesRefusal, ses_refusal_write, ses_edit_diagnostic | editing retains first diagnostic and range |
| edit::Edit {path,before,after,diff,at}, Edit::entry_only | SesEdit, ses_edit_entry_only | edit owns candidate until commit or rollback |
| edit::{apply,check,check_in_capture,locate_in,locate_in_capture_with_design,locate_in_capture,locate_in_with_design,locate_at_with_design,locate_at} | ses_edit_* | editing checks site against source graph |
| edit::{mapped_with_design,mapped,mapped_source_with_design,mapped_source,mapped_source_in,restored_token_value,compile_refusal,input_refusal} | ses_edit_* | editing owns overlays and compilation result |
| request_json::Error::{Invalid,Unsupported}, Display::fmt | SesJsonError, ses_json_message | parser publishes typed failure and UTF-8 bytes |
| request_json::Body::{Scalar,Number,Array,Object,parse}, PartialEq::eq | SesBody, ses_body_parse, ses_body_equal | assertion owns decoded tree and digit bytes |
| request_json::{parse_expected,matches_request} | ses_parse_expected, ses_matches_request | assertion borrows issued work and drops scratch after matching |
| test_driver::CompileMode::{Development,Authored,Verification,engine} | mode tag, ses_test_engine | driver selects compilation mode |
| test_driver::Failure::{Fetch,Call,reply,step}, Hit {work,reply} | SesFailure, ses_failure_reply, ses_failure_step, SesHit | fault table owns rules, errors and admitted hits |
| test_driver::TestResult {assertions,failures,hits,carrier_asks} | SesTestResult | driver transfers results to caller |
| test_driver::{start_replay,parse,run,run_step,settle} | ses_test_start_replay, ses_test_parse, ses_test_run, ses_run_step, ses_settle | driver owns test session, app copy and fault table |
| test_driver::start_observed_module_collection | ses_start_observed_module_collection | origin owns writer and observation callback |

## Running the session checks

Use `./check.sh` with LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN,
RUST_TREE, LASER_CACHE_DIR and a private CARGO_TARGET_DIR set. Cargo
uses the pinned toolchain offline with the lockfile. Give the target a
short parent path supporting Unix sockets. Scratch copies live in
session_oracle and session_measure under the target directory. The
runner replaces those copies. No source changes go into RUST_TREE.

Use `./check.sh build` for just the production native archive, ABI
and wasm32 module with Lean checking. It skips Rust, record probes,
replays and fault injection and leaves joined.json untouched. Use
`./check.sh joined` for the additional verification and record probes.

The default check validates [GROUPS.tsv](GROUPS.tsv), sends all 49
frozen descriptors across a module boundary and builds the landed
groups in dependency order on both targets. It runs their combined
portable suite on native O3, ASan/UBSan, Pilot and wasm32. See
[joined.json](joined.json) and [suite.json](suite.json).
It links the generated Rust interface for checks, archive, sources, transport,
jobs, editing and commands against
one native archive in the scratch workspace. It regenerates the
vectors from Rust, compares generated cases and tries skipped calls.
It runs native, sanitizer, Pilot and wasm32 replays, seeded faults and
the two Cargo suites against both the stock and adapted workspace.
The hourly handle test runs separately with the local browser.
It returns failure if a suite fails on either path. See
[evidence](evidence.json) and the [command and failure log](checks/evidence.json).
Each writer owns a single coverage table. The combined replay includes
the [commands group](commands/coverage.csv) and the earlier
[lead command comparisons](cli/README.md). The latter have no extra
coverage rows. No credit accrues from
passing a Rust test that uses another group's original implementation.

For the cross-crate image projection, run
`python3 oracle/test_projection.py` from this directory with the same
environment. The test uses the engine/api assembler and runs
core-engine's captured batches on the session projection and the
original engine validators in scratch. The separate
[projection results](oracle/image_projection.json) carry no session
replay credit. Run `python3 oracle/test_seams.py` to check the export
inventory, test inputs, coverage and mutation samples.

The carrier integration also tests exact-engine-js-carrier. Set
`EXACT_TS_TOOLS_DIR` to an existing pinned esbuild and TypeScript
tool directory when the default Exact cache is absent. On Linux the
lead also checks the existing Bun cache for the two native packages
named by the Rust tools version. It links matching executables in
scratch. The check never downloads a package.

The lead runs other writers' checks in scratch. For the waits sample,
oracle/wait_replay.py verifies the original 293 mutations against a
digest covering the implementation, vectors, tests, ledger and shared
records. It reruns the 14 targeted faults and all other waits checks.
Changed inputs select the writer's full check instead.
If a report differs from the published bytes, the lead keeps its own
copy under `oracle/runs`
and records both SHA-256 digests in the aggregate. Use
`./check.sh --collect` to rebuild the index from saved evidence. This
mode runs no tests. It checks the digest before reusing a reproduction
and drops it when the writer publishes a different report. Use the
default command after any implementation or test change.

* `./check.sh providers` checks the [seven dependencies](EXPORTS.md#published-dependencies)
  on the three Laser test arms and wasm32. `python3 oracle/providers.py`
  compares the owner copies alone. Pass `--write` to refresh them.
* `python3 oracle/test_outcome.py` feeds the CLI verify and wait
  vectors through the [session outcome](EXPORTS.md#session-outcomes-for-cli)
  and the CLI cursor. `python3 oracle/outcome_sweep.py` verifies the
  focused mutation report. Pass `--run` after changing those inputs.
* `python3 oracle/test_seams.py` checks waiting-line counts, the export
  list and the mutation sample for each published K file.
* `python3 checks/oracle/test_install.py` checks the package and
  link names when a scratch workspace changes the K library or bindings.
* `python3 oracle/test_index.py` checks report isolation and collection,
  including rejection of altered reproductions and stale joined suites.
* `python3 oracle/test_combined.py` exercises nested imports and the
  rejection of two different definitions of a transitive provider.
  It uses LASER and CARGO_TARGET_DIR from the build environment.
* `./check.sh replay` runs the groups' frozen cases against one
  implementation on the three Laser test arms.
* `./check.sh k-only` also builds that suite with Lean and runs wasm32
  under Node. [The suite report](suite.json) lists the group counts.
  Neither replay option needs Rust sources.
* `./check.sh shared` tests the [published records and functions](EXPORTS.md)
  from a separate K consumer, including invalid calls and native and
  wasm32 row probes. Its default stack accommodates borrowed arenas.
* `./check.sh seam` reruns that consumer and checks whether the existing
  joined group report still applies. It rejects changes to the compiler,
  group source, dependencies or generated replay text. Rerun
  `./check.sh joined` and `./check.sh k-only` when a group adopts an import.
* `./check.sh bench` prints raw paired samples and records peak RSS
  and timings in [checks/bench.json](checks/bench.json),
  [sources/bench.json](sources/bench.json), [jobs/bench.json](jobs/bench.json)
  and [editing/bench.json](editing/bench.json).

The [checks interface](checks/README.md) describes the assertion packets
and fault tables. The [sources interface](sources/README.md) describes
the snapshot index, storage retries and selection movement. The
[jobs interface](jobs/README.md) covers worker lifetimes and paint ingress. The
[editing interface](editing/README.md) covers the candidate and writer. The
[commands interface](commands/README.md) covers CLI outcomes.

## Physical lines

The group K column counts implementations. The lead K file contains the
frozen declarations. The other columns are scaffolding and earn no port
credit. Generated files, vectors, vendored code and shell drivers are
excluded.

| Directory | K | Rust oracle | Rust adapter | Python including installer | K replay | Node |
|---|---:|---:|---:|---:|---:|---:|
| lead | 322 | 0 | 0 | 1893 | 140 | 0 |
| shared | 1800 | 36 | 0 | 114 | 1358 | 13 |
| checks | 1080 | 1576 | 764 | 1270 | 404 | 15 |
| sources | 837 | 1252 | 868 | 879 | 381 | 0 |
| jobs | 697 | 881 | 1067 | 833 | 424 | 0 |
| editing | 2671 | 4310 | 3488 | 2061 | 2009 | 0 |
| commands | 414 | 431 | 148 | 1272 | 45 | 15 |
| cli | 578 | 1733 | 532 | 990 | 183 | 0 |

See [research](research.md) for the ownership limits and failed tests.

## Carrier reporting

The lead reads the full Cargo logs from the carrier scratch directory
and separates filtered children in `oracle/runs/carrier_totals.json`.
To repeat that calculation while the build remains, run
`python3 oracle/children.py totals`. For the two extra harness controls
use `python3 oracle/children.py stock` or `python3 oracle/children.py rung3`
after the corresponding session package has run and before the next
overlay replaces its CLI. These repeat the complete notebook and
session unit targets with the thread limit on the parent harness alone.
