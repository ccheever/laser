# Hostless session verification

Experimental port of exact-session-verify. Shipping Rust stays in place.
The table defines the intended boundary. [Coverage](coverage.csv) distinguishes
implemented functions from plans. The nested [API](api/) has its own owner
and coverage. Paths here exclude that package.

## Public interface

| Rust item (including reexports) | K counterpart | Intended state owner |
|---|---|---|
| api | sv_run in the API package | API owns receipt validation and wire data |
| Options, Default, DEPTH, BUDGET | vfy_options | Walk owns bounds, merge mode, lowering policy, protocols and fault tag |
| Built, Seed, Refusal | vfy_build, vfy_seed, vfy_refusal | Walk selects a constructor, fault and typed error. Caller owns the engine handle |
| verify | vfy_verify | One run owns roots, frontier, projections, probes and claims until publication |
| served, SEED, receipt | vfy_serve, vfy_seed_name, vfy_verdict | Service owns process choice, option decoding and findings. Host supplies environment and child I/O |
| Answers, answer, stateful, state_key, reset, closure implementation | vfy_answer, vfy_provider | Provider owns external state. World owns cache and fork reset order |
| Process, start, Answers implementation | vfy_process | World owns request key, timeout and reply selection. Host owns channels and child |
| canonical::CanonicalState, from_core | vfy_canonical | K appends a tagged key to the core bytes and computes SHA-256. Core supplies opaque facts and work count |
| canonical::ExactStateIndex, Default, lookup_or_insert, merges, collisions | vfy_index | Index owns bucket order, retained bytes, indices and counters |
| canonical::StaticClass, CLOSED_STATICS | vfy_static_class | Immutable K inventory maps path and name to class |
| canonical::scan_rust_statics_in_source, verify_closed_statics_inventory | vfy_scan, vfy_inventory | K owns source cursor, test exclusion, discovery and diagnostics. Host supplies directory and file operations |
| scene_checks::Offset, HOSTLESS_SCENE_SCOPE | vfy_scene_request, vfy_scope | Snapshot owns offsets. K chooses samples and scope |
| scene_checks::OccludedControl, ReachabilityReport, passed, check_pointer_reachability | vfy_pointer | K owns eligibility, ancestry, ordered samples and misses |
| scene_checks::FocusReport, passed, check_modal_focus_and_back | vfy_focus | K selects top modal and orders focus violations |
| scene_checks::RouteCoverReport, passed, check_covered_routes | vfy_cover | K selects opaque top and collects interactive entries below it |
| scene_checks::QuietScrollAdvisory, check_quiet_scroll_advisory | vfy_scroll | K classifies tag and attributes, selects first literal ID and advisory |
| symmetry::SymmetryReport, eligible, analyze_file | vfy_symmetry | Analysis owns entity set and ordered disqualifications |
| symmetry::OrbitValue, OrbitState, OrbitRepresentative, canonicalize_orbit, receipt_scope | vfy_orbit, vfy_orbit_scope | Per-state table owns first-use ordinals across slots, URL, requests and events |

## Internal ownership

The walk retains parent indices across forks. A fork owns the engine until
its last observation. The world owns pending, cancelled and retired releases.
Failure and ordering probes keep their own schedules and witnesses. A replay
owns a fresh session, directory and checkpoint. The journal survives a child
exit. The host executes individual effects. No borrowed slice survives a call.
Unimplemented rows still have their original Rust owners.

## Reproduction

Source the port environment and set `RUST_TREE` to the pinned reference
checkout. Set `CARGO_TARGET_DIR` and `LASER_CACHE_DIR` to writable scratch
directories. Run `./check.sh` for differential evidence and `./check.sh bench`
for the paired projection workload. The K replay alone uses
`python3 oracle/check.py replay` with a writable TMPDIR. The native oracle
uses Cargo artifact messages to link the unmodified library. All vendored
base code comes from snapshot 006.
