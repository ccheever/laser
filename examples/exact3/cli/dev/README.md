# Development command

The dev group owns cli/src/ops/dev.rs and its submodules. The
following entries are active in the scratch CLI. See ../coverage.csv for what has run.

| Rust interface | K entry | Ownership |
|---|---|---|
| run | xcli_dev, xcli_dev_step | One request retains its runner, active build and terminal loans until exit. |
| TerminalGuard::enter, is_raw, suspend, restore, drop | xcli_terminal, xcli_raw | One state per guard. Keep the saved mode through suspension. Consume it before explicit restore or drop. The panic hook has a separate immutable copy. |
| interactive_tty | xcli_terminal | Short-circuit the four host observations. |
| SourceTarget, InputWatch::new, watch_macos | xcli_watch | Each run has separate import sets for its web and macOS targets. |
| InputWatch::observe, rebuild | xcli_observe, xcli_rebuild | Keep partial observations until the next complete observation for that target. Compare snapshots around each callback. |
| RouteRow, match_route | xcli_route | Return a slot in a borrowed route table. |
| DevServer::bind, url, port, rebuilds | xcli_server | K requests listener operations and retains the chosen port and generation number. |
| BuildOutcome, DevServer::rebuild, shutdown | xcli_publish, xcli_shutdown | Publish the selected snapshot before releasing its predecessor. Shut down the listener before releasing run data. |

The host supplies filesystem and TTY observations and performs
requested child, listener and timer operations. Tests model the
terminal devices and the panic hook in private memory.

Run ./dev/check.sh for the K, Wasm, Rust and directed fault checks.
The k mode needs no Rust checkout. The sample mode exports the
replay tests to Node and reads any replacement source below
KMUTATE_ROOT. The bench mode also records paired costs.

The terminal task codes are 0 enter, 1 suspend, 2 release, 3 panic
and 4 interactive detection. The caller starts with operation 0 and
returns the previous request number, OS success and observation.
Requests 1 and 2 query TTYs, 3 reads the mode, 4 sets raw mode, 5
restores, 6 registers the hook, 7 invokes the callback and 8 and 9
read the two environment flags. Returns 10 through 13 mean finished,
failed, interactive and noninteractive. Zero rejects a bad completion.
The host owns the child process, hook, mode bytes and callback result.

## Watch

xcli_watch owns the frame for new, native refresh, ordinary rebuild
and manual rebuild. The host runs the directory operations in order
and holds live handles until K requests close. xcli_watch_put orders
the name and stamp rows. Each has a web bit, a native bit and an
independent captured bit. xcli_observe clears one target on complete
observations. xcli_watch_retire compacts only the remaining union.
xcli_watch_record retains the first original spelling per target.
xcli_watch_spelling returns the offset and byte count for a probe.
The low halves of each row's two key fields name the normalized key.
Their high halves store optional offsets plus one into the same byte
loan, with lengths preceding the original bytes. Complete observations
clear the corresponding spelling and membership together.
xcli_watch_probe checks the previous stamp before an update.
A pending frame stays on the caller's stack during a build callback,
so a nested observe can replace the union without invalidating a loan.

The current adapter is tested with Unix paths. See research.md for
the provider and path limitations. All six publication tests passed with the K watcher
and the original server in the integrated run.

## Request path

The server keeps each request buffer private to one connection. A reader
calls xcli_http_next with an empty eight-word state and two 8192-byte
loans. Requests 1 and 2 ask for a clock check and a buffered read.
Advance the reader by slot 7. Result 3 borrows the method and target
from the request loan, separated at slot 4 and ending at slot 5.
Other positive results call xcli_http_issue for the code and message.
Zero rejects an invalid completion.

xcli_routes publishes five words per accepted row. Pattern, document,
map and redirect reference the text loan using a one-based start in
the high word and byte length in the low word. The fourth field stores
one plus the optional status. Zero denotes absence. xcli_route keeps
the first parametric candidate until an exact match. xcli_location
owns a private arena for a single rewrite. Retry short loans on -1.
A missing destination returns -2.

xcli_asset steps through components and requests link metadata, the
canonical path, an open, file metadata and a bounded read. Publish
only on result 7. xcli_resolve selects a route, direct file, directory
index, missing page or built-in response. xcli_serve requests one
snapshot, then selects the status, content type and body source.
xcli_reload and xcli_error_page build HTML. xcli_mime, xcli_http_header
and xcli_http_send select the wire format and write order. Host storage
for results stays live until the last write completes.

## Listener and generations

xcli_server starts from four zero words. Pass zero for automatic port
selection or one plus an explicit port. Requests 1 through 8 bind,
read the port, configure nonblocking mode, create the shutdown pair,
read the clock, prune, create the directory and start the worker.
Result 9 publishes the listener. Results 10 through 15 select the
error text. xcli_shutdown orders wake closure and worker join.

xcli_listen drives the accept loop, including interruption, shutdown,
overload and delay. The host rechecks xcli_slot during each atomic
update. Guard release is an atomic decrement. xcli_publish controls
eight words per server. The generation is monotonic across failures.
Publish the snapshot before discarding an older directory. Only a
success rotates the pair of retained directories. Host operations
supply the build envelope, paths, rendered records, file handles and
synchronization. Stale names must pass xcli_stale before a PID probe.

## Command and simulator

Start xcli_dev with seven zero u32 words. Word zero is the pending
operation. After the app and terminal probes, pass that same state
to xcli_dev_once for a single build or xcli_dev_step for the event
loop. The controller chooses the active hosts, distinguishes a TTY
from a successful raw-mode entry, and tracks the listener, manual
refresh and deferred error. Each call issues at most one operation.
An unexpected completion returns zero. The host holds paths and
handles across calls and lends text for the duration of a call.
xcli_dev_line renders instructions and reports. xcli_dev_result
constructs the JSON success value. Retry a short buffer with the
same inputs. Rust converts the result to the public outcome.

xcli_sim owns one pending operation and one query-source word.
It orders lookup, inventory, installation probes, remembered device
lookup, ranking, optional prompt and persistence. xcli_bundle
validates the manifest and prefers the nested ID, including a
non-string override. The vendored Apple device functions consume
length-prefixed borrowed rows and return indices into the inventory.
The Rust adapter holds the original device records and realizes
Selection. xcli_sim_pick validates prompt input and cancellation.

## Platform runners

One simulator runner owns nine u64 words. The pending request and
task identify the next completion. xcli_dev_ios distinguishes the attempted
generation from the published one. It releases the previous generation
only after launch, tracks the active simulator, and orders log stop,
wait and restart. Zero denotes no PID. A present PID is encoded as
one plus the observed u32. The host retains the device and publication
handles until K requests replacement or the runner goes out of scope.

xcli_mac owns seven words per runner. The pending operation, active
flag, generation, child and bundle presence, rebuild count and build
status survive across host calls. Install the candidate child before
retiring its predecessor. xcli_mac_bundle selects the cache entry
eligible for removal after a failed spawn or a successful switch.
The host performs the actual build, child operations and filesystem
effects. Both runners start with zeroed state.

## Apple device provider

The simulator adapter uses unchanged sources under vendor/apple.
The assembler selects the device functions and their dependencies
from apple/tool/devices and the shared types file. The Rust bridge
reuses the provider's public HumanSimulator and Selection types and
supplies simulator::simctl. The inventory, pool, remembered file,
installation probes, raising the device, launch command and log
arguments go through the K provider. All four interactive provider
tests also execute on the joined library with isolated temporary
storage. They do not launch a real application or simulator.

The default dev check also runs the publication handoff tests in
oracle/web_peer.py. The upstream web sources and frozen descriptors
are unchanged in vendor/web. These tests check handle ownership across
retries and refusals. The live Rust web session remains the provider
until it can lend actual prepared pages and return the build envelope.
