# Apple origin in Laser K

Experimental. Keep the shipping crate. This is a partial port. See
[coverage](coverage.csv) for the boundary actually exercised. K names
omit the ao_ prefix. Fixed-width words cross the boundary and Rust lends
the associated typed object for a single request. A refusal publishes no
new session. An unexpected trap discards unpublished work.

| Rust entry or type | K counterpart | Owner and lifetime |
|---|---|---|
| create_links exported as exact_origin_links_create_flat, exact_origin_links_create_projected or exact_origin_links_create_notebook | product, bind | K selects the reader, collection, writer, clock bits and wake. Rust binds the pointers and holds the repr(C) registry at offset zero until take |
| exact_origin_links_projected, exact_origin_links_account, exact_origin_links_account_projected | product, account | Selection changes the reader independently of writer when choosing account |
| exact_origin_links_lists, exact_origin_links_list_seek, exact_origin_links_requests, exact_origin_links_requests_account | register, scan, check_links | K updates the projected switches and requests callback installation. Apple session owns callable entries |
| Product::selected, new, for_plan, as_flat, into_raw, take | product, bind, start, style | K checks clock and archive agreement. Rust binds the selected pointers, boxes the product and consumes it once |
| OriginEngine(pub Collecting), Collection::Capability, opening, take_collection_work, deliver_collection, close_served, unsaved, unconfirmed, rollbacks_owed, unstored_replies, unshown_refusals | Rust forwarders | Collecting owns capability, work queue and counts. K admission precedes creation of this engine |
| exact_apple_origin_start, collection::start, PROJECTED, projected | entry, collection, partition, start, draw, style | K orders decoding, selection and checks before lease. Writer owns directory, styled session receives launch and secure draws |
| Directory, open_next, open_next_when, open, close, destroy | directory, directory_result | Store owns admission callback, epoch and OS handle. Close consumes the handle |
| Attempt, exact_origin_begin, exact_origin_pump, Pumped (Waiting, Ready, Refused) | begin, window, path, attempt, signal | K controls progress, wakes belong to host until last reference drops. Ready transfers exactly once |
| RetryAt (Never, Later, Busy), exact_origin_retry, exact_origin_message, exact_origin_deadline_ns, exact_origin_drop | retry, message, remaining, attempt, access | Attempt retains refusal text through drop. Waiting borrows a monotonic deadline |
| exact_origin_session_pump, exact_origin_post_released | session | Rust owns the certified start and posts released work. K requests pruning after settlement |
| exact_origin_view_open, open_wall, open_clocked, open_monotonic | read, scheme, open, bracket, boot, local, zone, wall, live, offset, time, lend, diagnostic | K chooses samples and validates launch. System lends local time and elapsed readings |
| exact_origin_view_live_clock, deadline, wake | base, elapsed, deadline, leeway, due, route | AoQueue keeps a shared zero and absolute wake cutoff |
| exact_origin_view_press, text, scrolled, run, field_edit_queued | AoQueue, route, drain, arrive, held | Session queues arrivals, advances clock before each and retains first refusal |
| exact_origin_view_resize, take, acknowledge, refuse, error, free | session, view, accept, verdict, diagnostic | Engine owns revisions until take. K owns pending and saved errors. Rust lends published bytes and transfers the revision |
| exact_origin_view_take_haptics, identifiers, scroll_quiet, scroll_interactive, take_renewed | session | Host lends callback and cursor. The two no-op callbacks stay in Rust |
| exact_origin_view_native, native_decision, acknowledge_dialogs, set_presented_dialogs, image_sizes | native, dialog, images, image | K checks tags and source bounds and filters dialog actions. Rust retains decision output and presented nodes |
| exact_origin_probe_attempt, live, keep, finish, hold_open, hold_covering_reads, hold_edit, open_main, store_on_edit | Rust fixture | Mutexes, notifications, measured stores and callbacks stay with the test host |

The view and probe rows abbreviate the common exact_origin_view_ and
exact_origin_probe_ prefixes. The generated product supplies
exact_apple_origin_product_links. The host supplies SecRandomCopyBytes,
localtime_r and clock, signal, release, measure and display callbacks.

## Run

Supply LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN, LASER_CACHE_DIR,
CARGO_TARGET_DIR, RUST_TREE and the pinned RUSTUP_TOOLCHAIN. EXACT3_BASE can supply the pinned Rust tree if RUST_TREE is unset.
Run `./check.sh` here with Cargo's locked dependencies available offline.
The check builds the portable functions, the queue owner and the K startup
provider, verifies each vendored file against its source, re-harvests
[the vectors](oracle/vectors.txt) and writes [evidence](evidence.json).
A stock build and a disposable overlay leave the Rust tree unchanged.
[The case log](oracle/cases.tsv) lists successful generated binding calls
on each original test's thread. [The audit response](AUDIT-RESPONSE.md)
explains how a separate test changes successful K answers and checks
the consumer. NaN results compare by class. Other floating-point results
compare by bit pattern, including negative zero.

- `./check.sh build` needs only the vendored K and build environment.
- `./check.sh bench` prints raw paired boot and timer samples.
- `./check.sh replay` runs the committed vectors on all three Laser test
  arms without Cargo. `./check.sh seeds` runs the direct fault controls.
- `./check.sh mutate` and the full check compare each implementation
  and its focused test input with [the recorded hashes](mutation-pins.json).
  They verify all saved result rows and run kmutate on changed inputs only.
  The digest includes K_PIN, the runner and provider bytes. Have kmutate
  and Node on PATH. Two workers run at most 40 faults per file. A focused
  Wasm check screens mutations before three-arm replay. The owner uses
  its native driver. A failed sweep leaves
  the committed results intact.

### Reproducing the integration counts first

Run `./check.sh integrated` with a separate CARGO_TARGET_DIR. This builds
the K archives and selects only `cargo test -p exact-apple-origin` and
its dependency graph under the lockfile, with test debug information
disabled. The contract compiler is a substantial development dependency.
The native-image flags require a separate set of dependency artifacts.
No workspace build or reverse-dependency query is needed for this stage.
On Linux the host supplies pthread_main_np to the original startup probe
using the initial thread ID. The Rust and K-backed tests use the same
host operation. The Linux fixture supplies its own random key source.

The initial timing from an empty Cargo target directory was 15 min 2 s
on macOS arm64 with two build jobs. That run included all five stock
and adapted selections. It preceded the final per-binding perturbations.
It gives a local baseline for the dependency build. The reviewer reported
over 25 min in Cargo alone on a heavily loaded Linux host. A repeat
with cached dependencies and all final answer controls took 3 min 31 s
on the Mac. The full check took 11 min 40 s with cached dependencies.

The stage prints all five stock and adapter counts and writes
`apple_origin/integrated-tests.json` and `apple_origin/cases.tsv` under
CARGO_TARGET_DIR. It runs the answer perturbations and the adapter probes
against the committed observations. The full check also regenerates those
observations from Rust, checks the reverse tree, the generated inputs and
the portable targets, and runs the mutation sweep. Run stages sequentially
when sharing a target directory.

## Boundary and size

The product borrows seven fields of the current registry on each call.
K imports the unchanged AppleRegistry declaration, builds the mask, edits
the switches, and requests installation of the row-pair callback. On
admission K scans the plan and requests account classification only when
needed. The adapter lends node kinds in batches of 256
and each name directly. K merges each reply into a two-bit summary.
The host retains the foreign pointer. External setters can mutate the same registry.

The FIFO owner publishes only a complete row, rolls back partial payload
allocation and retains the front on a short output loan. Cancel and the
last pop clear both arenas. A failed allocation returns false. The test
adapter treats failure as fatal at the infallible Rust push_back boundary.
Only fixed-width tags, numbers and borrowed slices cross into K.
Rust still owns the launching and engine objects, deadlines, platform
closure lifetimes, the published C buffer and revision transfer.
The native owner imports AoArrival from types.lsrk and stores pending
errors in a third byte arena. Two marks preserve a failed clock turn
and the first failed arrival while later events run. The unmodified timer
fixture takes a private String directly, so test builds expose a copy
read from K. The public error entry always consumes the K bytes. Optional
entry tests on a host do not exercise a UIKit application.

For paths and messages the adapter lends up to 64 KiB. K selects
UTF-8 boundaries, sizes and renders each window, including the final
incomplete sequence. A host Vec holds the assembled C field. The image
entry lends just the requested bytes with the whole arena length in u64.
K checks the range, loan length and source encoding. A URL, engine text
loan or queue arena can still reach the u32 provider limit.

Four files have complete K request logic at rung 2. The attempt frame
selects a single live payload. The Rust slot holds the worker or C bytes
and releases it on the K transition. Clock sampling and the OS time
conversion return completions to K. Collection invokes the selected provider
operations in K order. Directory admission stays inside the store operation.
The registry layout and presentation pointer returns remain partial. See
[registry](repro/registry.lsrk) and [revision](repro/revision.lsrk) for
the rejected types. No real dependent exists at the pin for rung 3.

There are 852 local K lines including the shared types. Scaffolding is
excluded from this count. The harness has 1,357 Rust lines, 1,219 Python,
501 K test lines, 11 JavaScript, 9 C and 43 shell including check.sh. The
adapter has 849 Rust and 340 Python lines. The unchanged origin-start
carrier adds 1,145 vendored Rust lines. Generated bindings and staged
source copies live only in the build directory. See [research](research.md)
for the provider list, measurements and open work.
