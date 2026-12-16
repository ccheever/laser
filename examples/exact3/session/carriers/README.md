# Session carriers

The channel owns the ticket index, notice queue, wake policy and process
generation. K allocates and releases cells from a growable word slice.
The host owns the physical loan, opaque engine replies, OS handles, locks, clocks
and callbacks. The lead owns the layouts in ../types.lsrk and ../shared/.
The adapter is experimental. See coverage.csv for the evidence level.

| Rust item | K counterpart | Ownership and handoff |
|---|---|---|
| Carrying, built (built_carrier) | SesCarrying, ses_carrier_builder, ses_carrier_build, ses_built_carrier, ses_carrier_built | K selects one engine or registered operation and retains its factory or refusal handle. The host supplies the executable or callback. |
| Starts and Carried::started | SesLaunch, ses_carrier_supplied, ses_carrier_factory, ses_carrier_dispatch, ses_carrier_command, ses_carrier_spawned | K authorizes one command per epoch. A failed spawn consumes its epoch. The host invokes the factory and reports the result. |
| AppCarriers, From<Carrying>, From<Arc<F>>, with_module, with_collection_module | SesCarriers, ses_carriers_from, ses_carriers_with_module, ses_carriers_with_collection_module, ses_carrier_links | K selects registered links. K consumes the one-shot factory before the host invokes the closure. |
| AppStartup, COLLECTION_LINK, select_startup, start_module | SesStartupChoice, ses_carrier_select, ses_carrier_choice, ses_carrier_start, ses_carrier_message, ses_carrier_begin, ses_carrier_finish | K consumes the selected operation and verifier once and orders readiness. The host executes calls and supplies the constant to Rust siblings. |
| ModuleFactory | SesModuleFactory, ses_carrier_module, ses_carrier_open, ses_carrier_opened | K selects the plan and binds either a worker or diagnostic to the notice link. |
| ModuleAsk, post | SesPost, SesAsked, ses_carrier_sender, ses_carrier_post, ses_carrier_posted | One exclusive submission after saving the capability. The host calls the registered worker outside the lock. |
| ModuleNotice | SesNotice, ses_carrier_bind, ses_carrier_unbind | K retains epoch, ticket, tag and payload handle until dequeue, cancellation or reset. The host stores the opaque Heard value. |
| CarrierStarts, Default, Clone, counting, count | SesStartCounter, ses_carrier_counter, ses_carrier_observe, ses_carrier_count | One K cell per counting observer. Rust clones its Arc and serializes access with a mutex. Disabled observers have no shared allocation. |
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
is scratch. The Rust API erases the origin of a boxed Starts. A channel receiving
that value registers it as a supplied factory, including when the engine
produced the executable. A failed build supplies only a diagnostic.
The host retains the high-water allocation until retire, then releases
the reply vector and shrinks the loan to K's reset header. The extra BTreeMap exists only under cfg(test) to support the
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
  arms, runs the generated comparisons and checks the sweep receipt.
  Both omission and replacement probes run on each replay. It writes
  evidence.json. Only `./check.sh record` refreshes the vectors.
- `./check.sh` also copies the workspace to a disposable carrier_oracle
  directory under the target. It runs an example against both versions,
  builds CLI bins, and exercises exact-session, exact-session-host-engine
  and exact-engine-js-carrier,
  including separate ignored Caltrain and hourly calls. It writes failures
  into evidence.json. The comparison fails on changed failure names,
  counts or child summaries, missing results, build errors or a changed
  public trace. The integrated flag also requires both suites to pass.
- `./check.sh pipe` repeats the supplemental isolated comparison using the
  debug serde and serde_json artifacts reported by Cargo. It uses
  projected engine values. `./check.sh pipe-opt` adds optimization to
  both Rust projections and retains debug assertions and overflow checks.
  See oracle/pipe-shared.txt and oracle/pipe-shared-opt.txt.
- `./check.sh bench` prints seven raw pairs for the wake workload.

## Mutation inputs

Run `./check.sh refresh` to measure the directed batch without the
receipt. Regular replay compares the compiler pin, generated program,
shared providers, local and vendored sources, vectors and harness files
against oracle/km/directed.inputs.json. A miss runs the batch again.
`python3 oracle/receipt_test.py` checks invalidation after refresh.
Stale sample receipts are listed as historical and contribute no counts.

To sweep the channel set SES_STARTUP to the absolute path of ../types.lsrk
and TMPDIR to private scratch. Set LASER and LASER_CACHE_DIR as for the
portable replay. Run the following from this directory.

```sh
kmutate channel.lsrk --root . --max 40 --jobs 2 \
  --fast 'python3 oracle/channel_mutate.py' \
  --run 'python3 oracle/mutate.py' --out "$TMPDIR/channel.tsv"
```

Check the survivors against mutation-survivors.tsv. Record the reviewed
sample and its sweep.sample_inputs hashes together. The exact audit
controls are described in [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md).

## Size

The four implementation files total 607 lines, excluding the unchanged
base text provider. Scaffolding includes 746 lines of Rust oracle code,
770 of Rust adapter code, 399 of Python harness code, 586 of Python
adapter and probe code, 496 of K test helpers and 15 of JavaScript.
Generated ABI bindings, frozen data, scripts and scaffolding earn no
ported lines.
