# Origin start in Laser K

Experimental Unix port of exact-origin-start. See [coverage](coverage.csv) and
[the check record](evidence.json) for the tested split. The
[audit response](AUDIT-RESPONSE.md) links findings to regressions.
The caller owns opaque Rust capabilities, paths, clock handles, closures,
worker and channel endpoints. K controls operations on those handles and
publishes results only on a completed transition. Each start has private
storage. A dropped report goes back to its sender for disposal. An
unexpected trap invalidates the operation and leaves its charge unknown.

| Rust public surface | K counterpart | State and lifetime |
| --- | --- | --- |
| account_directory, AccountDirectory::new, path | ost_absolute, ost_path_header, ost_width, ost_path_size, ost_path, ost_suffix, ost_segmented, ost_chunk | K validates and builds directory bytes. The caller retains the immutable result. |
| StartRefused { name, path, why }, Why (all variants), Retry { Later, Never } | ost_plan, ost_needs, ost_capacity, ost_message, ost_piece, ost_chunk, ost_retry | Borrowed name, detail and stored identity. Only the caller retains the private log path. K owns presentation and retry policy. |
| Why::product_links, StartRefused::envelope, message, retry, Display | ost_decode, ost_message, ost_retry | K selects the named partition failure or unnamed decode error and emits UTF-8. |
| Collection, Capability, opening, take_collection_work, deliver_collection, close_served, unsaved, unconfirmed, rollbacks_owed, unstored_replies, unshown_refusals, paged_worker | ost_launch, ost_run | Engine owns capabilities and supplies completions. K orders requests, selects the worker and accounts for delivery. |
| Door::post, pumped, close, AsyncClose::detach_on_drop, worker_ended, begin_close (Worker and Writer) | ost_run, ost_writer | Host executes worker primitives. K orders wake marks, stops admission and chooses close mode. |
| Catalog, ProductLinks { collection, writer }, Launched { app_id, epoch } | ost_admit, ost_launch | Borrow the plan, transfer its checked selection to the opener and its writer links to the worker. |
| start, start_reading, start_admitted, start_account, check_installation_directory | ost_reader, ost_decode, ost_admit, ost_install, ost_reason | K orders validation, catalog and worker requests. Reader, product selector, catalog and opener are host callbacks. |
| Writer, into_worker, Drop | ost_writer | One worker slot, transferred once or released by close or detach. |
| Starting::pump, joining, deadline, Progress { Waiting, Ready, Refused } | ost_launch, ost_writer, ost_time, ost_deadline | K owns launch and opening states and each wait window. Host provides monotonic time and the engine slot. |
| Started { engine, outstanding, refused }, with_door, door, answers | ost_run | Host lends the engine, substitutes the door or clones the channel handle. K owns counts across substitutions. |
| Started::pump, post_released, hand | ost_run, ost_hand | K drains reports, posts released batches, answers returned posts and charges spent capabilities. |
| Started::end, begin_close, Closing::pump, CloseProgress { Closing, Closed } | ost_run, ost_notify | K snapshots obligations, requests cancellation, drains, then requests one close. Host owns callback and result channel. |
| Ended { unsaved, refused, unconfirmed, waited, unstored_replies, store_close }, Default | ost_run | K publishes final counts, wait and close outcome once. |

## Reproduction

Source the pinned environment. Supply `LASER`, `LASER_LEAN_CHECK`,
`K_PIN`, `EXACT3_PIN`, `RUSTUP_TOOLCHAIN`, `LASER_CACHE_DIR` and
`CARGO_TARGET_DIR`. Use writable cache and target directories outside
the checkout. The runner needs Cargo with the pinned dependencies cached,
clang, wasm-ld, Python 3, Node and kmutate. Set `RUST_TREE` to the Exact3
checkout for the native comparisons. On macOS the runner respects
`SDKROOT`, with the previous Command Line Tools SDK as a fallback.

Run one command at a time. The script locates the crate from its own path.
It writes generated files under `$CARGO_TARGET_DIR/ost`. The tracked
[evidence](evidence.json), [mutation sample](mutation-results.tsv) and
[benchmark](oracle/baseline.csv) are snapshots from a reviewed run.

* `./check.sh` verifies K, builds a release archive, runs the stock tests,
  compares the committed vectors, runs three-arm and wasm32 replay, and
  checks the adapter and mutations. It produces `evidence.json` and
  `mutation-results.tsv` in the output directory. The adapter replaces all
  three original source files in a disposable workspace. The runner checks
  unmodified test sources byte for byte and compares each host's test names
  and outcomes for exact-origin-start and exact-auth-door.
* `./check.sh k` verifies K and runs all four replays with no Rust tree.
  `./check.sh bench` records 11 optimized sample pairs in `baseline.csv`.
* `./check.sh harvest` stages new reference vectors under the same output
  directory for manual review. None of these commands edits this checkout.

## Boundary and evidence

K decides each next request and consumes exactly one completion. The
20-word private frame in [run.lsrk](run.lsrk) carries the counts, remaining
batch, cancellation debts, close status and Rust arithmetic mode. One start
holds its phase and its writer disposition across calls. The two public
counters are mirrored at call boundaries so external code that reads or
sets them sees normal Rust fields. The adapter holds the single-use opener, engine, typed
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

A separate differential target temporarily includes a copy of the stock
source alongside the adapter. It compares one million seeded inputs each
for `account_directory`, `AccountDirectory::new`, `message` and `retry`.
The raw Unix base can contain arbitrary bytes. The key is a Rust string.
The original source copy and this target are removed before integration.
The negative controls in [skip.py](oracle/skip.py) intercept the generated
bindings in a separate scratch build. Isolated tests, argument values and
the caller of the checked clock distinguish uses of a shared entry. Each
of the 46 controls must fail its designated test with the injected error.
The unmodified suites then run with the ordinary generated bindings.

K returns status 96 for subtraction underflow, 97 for addition or deadline
overflow, 98 for a debug post assertion and 99 for protocol errors. The
adapter restores panics. Counters wrap explicitly in the default Rust
release profile. The supported hosts have 64-bit `usize`. Each K slice
has a u32 length. K reads the first path byte and the full u64 key length
before requesting any bulk data. Native path bases and messages above
65,536 bytes use multiple loans. K constructs the path suffix and selects each
literal and field of a refusal. The driver supplies the requested bytes
in chunks and allocates the output once. K computes exact sizes in u64
and omits unused fields, including the system diagnostic for denied access.
Only the complete result must be valid UTF-8 for a message. The chunk
boundary can split a scalar. Host address space and allocation limits
still apply.

The Linux-only account workloads run separately on the same sibling and
draft inputs. The extra target lifts the platform guard in a scratch copy
for the trace parser and the four child launches. Only Linux with strace
can check actual syscall counts. The host's native worker and store do
not run in wasm32.

Scaffolding counts exclude generated bindings and data. The adapter has
1,152 Rust lines including the link script, declarations and tag conversion.
The oracle and benchmark have 1,176 Rust lines, 663 Python lines, 366 K
test lines, 13 JavaScript lines and a 45-line shell runner. The implementation
has 475 K lines before vendoring. No scaffolding contributes to ported lines.
