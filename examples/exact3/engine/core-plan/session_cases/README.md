# Session test replay

This group owns fixtures only. Its eleven paths define no public library
items. The table includes the restricted test helpers. The original tests
remain the oracle. All production names below belong to the session group
or the provider listed. See the [plan](../PLAN.md) for the owner ABI.

| Rust test path or helper | K interface exercised or needed | State and authority |
|---|---|---|
| tests/state.rs | cp_session_launchable, cp_session_mount, cp_session_advance, cp_session_values | CpSession owns the clock and staged intents. Rust observes the published graph and revision after refusal and retry. |
| tests/events.rs | cp_session_preflight, cp_session_candidate, CpSession 16 and 17 | K selects arguments and stages time. Rust lends event values, runs remaining expressions and retains the earlier reader. |
| tests/routes.rs | cp_session_guard_writes, cp_session_url, CpSession journal, cr_router | K selects writes and journal order. Eval owns router identity. K checks guard calls, names and binding gaps. Rust supplies parsed style alternatives. |
| src/state/settings_tests.rs | cp_settings_start, cp_settings_next, cp_settings_answer | CpSession retains the cursor. The test store owns its read and write log. Save follows acceptance. |
| src/state/budget_tests.rs | cp_session_region and mounted region operations | Session selects work. Region providers charge rows in document order and the turn owns rollback. |
| src/state/component_work_tests.rs | session/components.lsrk and cp_mounted_instances | K selects component contexts. The graph retains frames and counters. |
| src/state/data_work_tests.rs | session/answers.lsrk and cp_image_read | K selects pending replies and graph reads. The data book owns member identities. |
| src/state/door_tests.rs | session/answers.lsrk and settlement | The book owns capability, cancellation, credit and retry. K selects the delivery order. |
| src/state/landed_tests.rs | session/region_work.lsrk, cp_mounted_install | K selects work and installation. Fetch owns decoding. Lists and regions retain payloads and position information. |
| src/state/remount_tests.rs | cp_image_read and mounted region operations | Session selects reads. Data owns outstanding tickets across generations. |
| src/state_work_tests.rs | cp_image_insert, cp_image_read, cp_session_values | Session collects ordered subscriptions and stages writes. Core owns commit and epochs. Rust checks graph counters, layout and allocator observations. |
| work_tests::subtree_size | no production counterpart | Test counts Rust keyed nodes recursively. |
| work_tests::allocations, allocation_work, count_install | no production counterpart | Test allocator owns thread-local counters. |
| work_tests::abort_action | session action and settlement adapters | Rust test injects a refused core turn. |

## Checks

Run from this directory with LASER, LASER_CACHE_DIR, LASER_LEAN_CHECK
and CARGO_TARGET_DIR set. Use the pinned compiler and Rust 1.100.1. The
full check and benchmark also require RUST_TREE. Supply EXACT3_PIN when
the Rust source comes from an archive. The compiler version comes from
the executable and must agree with any exported compiler pins.

| Command | Scope | Output under `$CARGO_TARGET_DIR/session_cases` |
|---|---|---|
| `./check.sh` | Harvest fresh Rust answers, verify the committed vectors, replay every graph, test runtime calls and compare both Cargo packages | evidence.json |
| `./check.sh replay` | Replay committed inputs with RUST_TREE unset, build the session, timer, live and regions libraries and compile the generated regions binding | replay.json |
| `./check.sh bench` | Run optimized stateless advance on the same deltas in alternating order, discard the warmup and compare paired checksums | baseline.json |
| `./check.sh probe turns` | Run the selected three-arm comparison for kmutate in a copied tree. Other choices are clock, bounds, store, font and forged | Exit status |

Use `./check.sh probe-wasm turns` for the corresponding WebAssembly stage.
Both complete checks verify the recorded sweep inputs. See
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for the six findings, the exact
mutation controls and the split between Rust and K.

The checks leave tracked files unchanged. The parent orchestrator
removes evidence.json from its temporary group copy before invoking the
check. In that case the harness also creates the missing evidence there.
The benchmark reports peak process memory, including the driver. The
clock has finite results on every trace. Nonfinite inputs are checked
by refusal class and unchanged clock bits. No NaN payload is asserted
as a computed result. All finite outputs, including signed zero, use
the exact bits.

The full check compares test names and outcomes, confirms all assigned
tests pass and checks the entire census byte stream. It rejects any
new failure or missing result. The existing stock census failure stays
in the evidence. A matching run can pass this comparison while rung 3
remains blocked. See [research.md](research.md) for the limits.

## Scaffolding

The local harness contains 2,106 lines including check.sh, Rust,
Python and K templates. The eight vector files contain 689 lines. The
group owns no production adapter. The session group provides 3,988
lines of Rust and 2,059 lines of Python in its adapter directory. The
lead's 48-line regions helper uses the mounted adapter and compiler
wrapper from core-regions, 144 source lines before projection. The
separate core-route snapshot from 31a620780c includes 366 lines under its
oracle. These counts contribute no ported code.

The native observers log inputs and returned values. The separate
unprobed overlay forwards through the session and regions adapters.
The host supplies contracts, graph state, storage, allocation counters
and assertions. K executes session decisions, settings transitions,
clock updates, mounted-site selection and route validation. The harness
introduces no shared production declarations.
