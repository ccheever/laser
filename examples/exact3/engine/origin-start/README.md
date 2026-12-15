# Origin start in Laser K

Experimental Unix port of exact-origin-start. See [coverage](coverage.csv) and
[the check record](evidence.json) for the tested split.
The caller owns opaque Rust capabilities, paths, clock handles, closures,
worker and channel endpoints. K controls operations on those handles and
publishes results only on a completed transition. Each start has private
storage. A dropped report goes back to its sender for disposal. An
unexpected trap invalidates the operation and leaves its charge unknown.

| Rust public surface | K counterpart | State and lifetime |
| --- | --- | --- |
| account_directory, AccountDirectory::new, path | ost_path_size, ost_path | K validates and builds directory bytes. The caller retains the immutable result. |
| StartRefused { name, path, why }, Why (all variants), Retry { Later, Never } | ost_capacity, ost_message, ost_retry | Borrowed name, detail and stored identity. Only the caller retains the private log path. K owns presentation and retry policy. |
| Why::product_links, StartRefused::envelope, message, retry, Display | ost_decode, ost_message, ost_retry | K selects the named partition failure or unnamed decode error and emits UTF-8. |
| Collection, Capability, opening, take_collection_work, deliver_collection, close_served, unsaved, unconfirmed, rollbacks_owed, unstored_replies, unshown_refusals, paged_worker | ost_launch, ost_run | Engine owns capabilities and supplies completions. K orders requests, selects the worker and accounts for delivery. |
| Door::post, pumped, close, AsyncClose::detach_on_drop, worker_ended, begin_close (Worker and Writer) | ost_run, ost_writer | Host executes worker primitives. K orders wake marks, stops admission and chooses close mode. |
| Catalog, ProductLinks { collection, writer }, Launched { app_id, epoch } | ost_admit, ost_launch | Borrow the plan, transfer its checked selection to the opener and its writer links to the worker. |
| start, start_reading, start_admitted, start_account, check_installation_directory | ost_reader, ost_decode, ost_admit, ost_install, ost_reason | K orders validation, catalog and worker requests. Reader, product selector, catalog and opener are host callbacks. |
| Writer, into_worker, Drop | ost_writer | One worker slot, transferred once or released by close or detach. |
| Starting::pump, joining, deadline, Progress { Waiting, Ready, Refused } | ost_launch, ost_writer, ost_time | K owns launch and opening states and each wait window. Host provides monotonic time and the engine slot. |
| Started { engine, outstanding, refused }, with_door, door, answers | ost_run | Host lends the engine, substitutes the door or clones the channel handle. K owns counts across substitutions. |
| Started::pump, post_released, hand | ost_run, ost_hand | K drains reports, posts released batches, answers returned posts and charges spent capabilities. |
| Started::end, begin_close, Closing::pump, CloseProgress { Closing, Closed } | ost_run, ost_notify | K snapshots obligations, requests cancellation, drains, then requests one close. Host owns callback and result channel. |
| Ended { unsaved, refused, unconfirmed, waited, unstored_replies, store_close }, Default | ost_run | K publishes final counts, wait and close outcome once. |

## Reproduction

Source the pinned environment and set `RUST_TREE` to the Exact3 checkout.
The runner uses `LASER`, `LASER_LEAN_CHECK`, `K_PIN`, `EXACT3_PIN`,
`LASER_CACHE_DIR`, `CARGO_TARGET_DIR`, Cargo, clang, wasm-ld, Python 3,
Node and kmutate. Run one command at a time from this directory.

* `./check.sh` verifies K, builds a release archive, regenerates the Rust
  observations, compares the committed vectors, runs three-arm and wasm32
  replay, mutates K, then records the evidence. Both the stock oracle and
  the integration run use a disposable copy under `$CARGO_TARGET_DIR/ost`.
  The adapter replaces all three source files in that copy. The runner
  verifies the original test files byte for byte before running the
  unmodified suites for exact-origin-start and exact-auth-door.
* `./check.sh k` needs no Exact3 sources. It verifies and runs the K and
  wasm32 replays. `./check.sh bench` records 11 optimized sample pairs in
  [baseline.csv](oracle/baseline.csv). It does not change coverage.
* `./check.sh harvest` refreshes the committed vectors from stock Rust.
  Use only when deliberately reviewing changes to the reference.

## Boundary and evidence

K decides each next request and consumes exactly one completion. The
19-word private frame in [run.lsrk](run.lsrk) carries the counts, remaining
batch, cancellation debts and close status. One start holds its phase and
its writer disposition across calls. The two public counters are mirrored
at call boundaries so external code that reads or sets them sees normal
Rust fields. The adapter holds the single-use opener, engine, typed
reports, work iterator, lease-owning worker and close observer. It executes
clock and channel primitives, converts enums, allocates the requested
output storage, and calls the existing dependency interfaces. Rust drop
order releases the engine before its writer. A returned report stays with
the worker. The portable ABI requires disjoint initialized buffers whose
lengths fit u32 and trusts the driver to supply correctly paired completions.

[cases.txt](oracle/cases.txt) records the fixture observations in test-name
order. A separate target wraps the tests' entry points and observes plan
projections, selection and catalog results, launch epochs, terminal
progress, end counts and the calls test's order. Waiting polls depend on
scheduling. The raw tests assert wake and time bounds. The K replay uses
the admission and decode projections, along with full byte vectors for
paths and messages and [state sequences](oracle/state.tsv) from a controlled
door. The adapter also runs the observed targets and compares the entire
trace. Test cases that exercise only a deliberately broken test double
have no library call to record.

The Linux-only account workloads run separately on the same sibling and
draft inputs. The extra target lifts the platform guard in a scratch copy
for the trace parser and the four child launches. Only Linux with strace
can check actual syscall counts. The host's native worker and store do
not run in wasm32.

Scaffolding counts exclude generated bindings and data. The adapter has
1,041 Rust lines including the link script, declarations and tag conversion.
The oracle and benchmark have 715 Rust lines, 470 Python lines, 217 K
test lines and 13 JavaScript lines. The implementation has 325 K lines
before vendoring. No scaffolding contributes to ported line counts.
