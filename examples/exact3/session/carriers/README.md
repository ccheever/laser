# Session carriers

The channel owns the ticket index, notice queue, wake policy and process
generation. K allocates and releases cells from a growable word slice.
The host owns the physical loan, opaque engine replies, OS handles, locks, clocks
and callbacks. The lead owns the descriptor layouts in ../types.lsrk.
The adapter is experimental. See coverage.csv for the evidence level.

| Rust item | K counterpart | Ownership and handoff |
|---|---|---|
| Carrying, Starts, built (built_carrier) | ses_built_carrier, ses_carrier_begin, ses_carrier_finish | The launch requests the build once. The host supplies a fresh command per process. |
| AppCarriers, From<Carrying>, From<Arc<F>>, with_module, with_collection_module | SesCarriers, ses_carriers_from, ses_carriers_with_module, ses_carriers_with_collection_module, ses_carrier_links | K selects registered links. The host owns the actual closures and consumes the one-shot module factory. |
| AppStartup, ModuleFactory, ModuleAsk, ModuleNotice, COLLECTION_LINK, select_startup, start_module | ses_carrier_select, ses_carrier_start, ses_carrier_message, ses_carrier_begin, ses_carrier_finish | K chooses the next effect. The host owns file and engine calls, callback objects, and the Rust constant for sibling modules. |
| CarrierStarts, Default, Clone, counting, count | ses_carrier_started increments the private channel count | The shared debug observer, including its atomic counter across channels, remains Rust. |
| Delivery, Carried, Hostless, new, ask, receive, failed | ses_carrier_new, ses_carrier_ask, ses_carrier_receive, ses_carrier_heard, ses_carrier_loss, ses_carrier_message | Each live leaf reserves one capability and source. ses_carrier_save and ses_carrier_take store and transfer all five fields and source bytes. Loss drains in unsigned ticket order. |
| CarrierChannel, new, with_starts, waking | ses_carrier_new | Each constructor initializes an idle channel with its own mailbox. |
| set_wake, session_owned, begin_pump, arm | ses_carrier_wake, ses_carrier_owned | The channel holds one callback reference and at most one posted signal. Replacing it even with None transfers ownership. |
| ask, cancel, is_pending, receive, retire | ses_carrier_ask, ses_carrier_cancel, ses_carrier_pending, ses_carrier_receive, ses_carrier_continue, ses_carrier_retire | A notice belongs to one generation. Cancellation unlinks a queued answer. Delivery or reset releases the capability. |
| start_app_with, module_carrier, arm_session, inline_ibex_carrier | ses_carrier_links, ses_carrier_begin, ses_carrier_finish, ses_carrier_new, ses_carrier_wake | The host connects the factory, compiler, worker and message sink to the selected session. |

Keep the mailbox locked through each K transition and its payload handoff.
Release it before invoking a wake, doing I/O or joining. The actor is the
only consumer. A reader may enqueue concurrently. A request for more
storage requires preserving the existing prefix and retrying. Use the
entire returned message size before exposing bytes. A short destination
is scratch. The adapter retains its backing allocation at the high water
mark. The extra BTreeMap exists only under cfg(test) to support the
unmodified seeded scan in Work::lookup.

## Reproduction

Set LASER, LASER_LEAN_CHECK, K_PIN, LASER_CACHE_DIR, RUST_TREE, EXACT3_PIN
and a private CARGO_TARGET_DIR. Use the pinned Rust toolchain, Node, Python
3 and a populated offline Cargo cache. The lane environment supplies
these defaults. Run from this directory. The JS dependent honors
EXACT_TS_TOOLS_DIR, if configured, for esbuild 0.28.2 and tsc 7.0.2.
The lead supplies paths to cached Linux binaries. On Darwin arm64,
the harness can project the checksum-verified cached npm binary and
matching cached Bun checker into the private build directory. No
downloads are attempted. Only unfiltered parent test binaries receive
--test-threads=1. Child processes keep the default output format.

- `./check.sh build` verifies and builds native and wasm32 without Exact3.
- `./check.sh replay` recomputes the committed vectors, compares all test
  arms and runs the generated message and mutation checks. It writes
  evidence.json. Only `./check.sh record` refreshes the vectors.
- `./check.sh` also copies the workspace to a disposable carrier_oracle
  directory under the target. It runs an example against both versions,
  builds CLI bins, and exercises exact-session, exact-session-host-engine
  and exact-engine-js-carrier,
  including separate ignored Caltrain and hourly calls. It writes failures
  into evidence.json and exits unsuccessfully on either suite's failure.
- `./check.sh pipe` repeats the supplemental isolated comparison using the
  debug serde and serde_json artifacts from the session build. It uses
  projected engine values. See oracle/pipe-initial.txt and pipe-repeat.txt.
- `./check.sh bench` prints seven raw pairs for the wake workload.

## Size

The three implementation files total 487 lines, excluding the unchanged
base text provider. Scaffolding includes 441 lines of Rust oracle code,
585 of Rust adapter code, 177 of Python harness code, 460 of Python
adapter and probe code, 304 of K test helpers and 15 of JavaScript.
Generated ABI bindings, frozen data, scripts and scaffolding earn no
ported lines.
