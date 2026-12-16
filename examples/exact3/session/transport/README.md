# Session transport

The interface follows [the session plan](../PLAN.md). Coverage tracks what
has landed. The unit of serialization is a single borrowed client line.
Raw Unix paths are bytes. API strings cross the boundary as UTF-8.

| Rust | K | State and lifetime |
|---|---|---|
| socket, socket_at | ses_socket_feed, ses_socket, ses_directory | K chooses canonical or original input and writes a temporary-directory socket path |
| id, default_dir | ses_id, ses_default_dir | K hashes canonical bytes and retains the original app spelling for the directory |
| under_session_root | ses_under_root, ses_transport_root_step, ses_root_begin, ses_root_finish | K compares components, requesting a resolved fallback only on a miss |
| ignore_session_root | ses_ignore | K requests exclusive creation, write and release |
| canonical_destination | ses_absolute_start, ses_absolute_page, ses_destination | K retries shorter prefixes and applies the remaining components in order |
| Client, Line, connect, over | SesTransportLine, SesClient, ses_client_attach, ses_client_detach | K controls stream acquisition and retirement. Host owns OS descriptors and the buffered reader |
| call | ses_client_call, ses_client_reply, host_receive | K spends one sequence before sending. A mismatched success cannot publish. A refused reply can still publish its nonempty checkpoint |
| checkpoint, refusals | ses_client_checkpoint, ses_client_refusal, ses_log_find | K owns the current bytes and ordered error ranges until detach. Callers receive independent copies |
| ask, verdict, work, outstanding | ses_client_pick, ses_log_page, ses_client_record, ses_log_publish | K selects a result or records a refusal and chooses the fallback |
| Engine::Capability, info, deliver | ses_client_info, ses_client_pick | Engine API owns CapabilityInfo. Transport passes a value copy and asks for a verdict |
| post, run, resize, refuse, acknowledge | ses_client_pick | Engine owns events and presentation. Only run defaults to Idle |
| sync | ses_client_pick | Return Answered or a verdict |
| take_work, take_cancelled, turns, url | ses_client_pick | Transfer matching payloads or return empty values |
| take_revision, open | ses_client_pick, ses_client_message | Preserve nested results. K chooses the refusal detail and recovery |

The host performs synchronous filesystem and socket operations. Session API
supplies typed values and request writes. The K host reader frames replies.
Rust decodes a completed frame with serde_json. No stream state
crosses clients. Release acquired handles on failed clone or detach.
The Rust test files stay unchanged. The lease registry belongs to session/host.

Run `./check.sh` with the compiler, Lean checker, pins, Rust tree and scratch
directories from the port environment. `./check.sh bench` measures socket
name derivation on absent Unix paths. Alternate optimized Rust and K runs,
check every result, record elapsed time and peak resident memory, and draw
no parity conclusion from shared-machine samples.

## Calls and data

Stage text, checksum and radix from vendor/base alongside the unchanged session
types.lsrk and the imported shared/client_log.lsrk and shared/root_choice.lsrk.
The session build combines absolute.lsrk, directories.lsrk
and client.lsrk in sources.order and moves imports to the top. No Rust source is
needed for the library or the frozen replay.

Each operation has its own synchronous context. Resource 1 is the
input path or reader. Resource 2 is the newly opened file or cloned
writer. The host cannot queue a second completion. Within that context,
K checks the session, epoch, serial, resource and byte count before an
edit. Directory operations 1 through 3 resolve a required name, a socket
name with fallback or a session root. Operations 4 and 5 request an
absolute path and its longest resolvable prefix. Operations 6 through 8
exclusively create the ignore file, write its body and drop the file.
The host supplies an error kind and keeps the original error for return.
A failed write survives the close.

The directory adapter projects Unix paths into 64 KiB windows. K
compares components with a pair of 64-bit cursors. It requests a
canonical lookup once on a lexical miss. A synchronous check owns one
ticket. Rust canonicalizes only on the pending request, copies the
request identity into the completion and returns the terminal contained
bit. A stale completion cannot advance the scan. A failed operation
consumes the ticket without comparing either name. The single-slice
ses_under_root entry also serves session/origin. The absolute path builder
requests the working directory only for relative input, preserves
two initial slashes and retains parent components for the prefix
walk. The kernel performs canonicalization, exclusive file creation,
writes and descriptor release. Rust supplies temporary and working
directories, preserves OS errors and materializes PathBuf results.
For a path wider than the lookup ABI, a zero prefix requests the
original full path from the OS. Unix rejects an overlong lookup before
a resolved suffix would need to cross the ABI. Socket hashing and root
comparisons can still process the original spelling in pages.

The client requests connect, clone, send, receive and the two drops as
operations 10 through 15. SesClient.stream names the reader while
attached. Its checkpoint field is a byte count. A shorter checkpoint
reuses its predecessor's capacity. Only Engine calls retain a refusal.
Each page owns two K arenas for message bytes and SesTransportFailure
triples of code, offset and length. Its SesClient.refusals counts local
rows. The shared SesClientLog keeps a u64 published count across pages.
K requests more directory space when ses_log_page returns zero. Each
page allows 16 rows and up to u32::MAX bytes, allocated as needed.
A failed append rolls back the partial bytes. After a successful write,
K checks the row count and publishes the size from the reservation.
ses_log_publish checks the prior ordinal.
Reading uses ses_log_find on the captured prefix. Each message and
checkpoint still crosses the ABI as a single slice.

The client links two entries from the host group's K source in libframe.a.
host_receive determines how much input to consume, retries interrupted
reads, checks the cumulative 16 MiB limit and copies the selected bytes.
When it refuses a chunk, host_problem writes the error message. The
adapter lends the uncommitted output and leaves a rejected chunk unread.

The adapter lends the directory storage and allocates opaque page
handles on K requests. The stream and each page have independent
SesTransportLine slots. Dropping the handles releases their arenas.
The ordinary native build links the shared modules directly. A second
archive supplies the native owner methods because the owner backend
accepts only record dependencies. The only handwritten unsafe declaration is in the separate
binding crate in oracle/adapter/send.rs. It permits moving exclusive
ownership of that allocation between threads. The slot has only
numeric values and its own arena memory. No input pointer escapes.
The public Rust Client remains a RefCell around the borrowed storage,
owner handles and two stream handles. In a wasm32 call a local K owner has the same methods.
Wasm32 has no persistent native binding.

Rust performs Unix operations, maintains the BufReader and projects
Engine and API values including request serialization, reply decoding, foreign Debug
output and platform error text. It allocates public return values.
The static recovery hint has a checked Rust projection. Rust implements
the Engine trait and converts enum tags. These keep client.rs partial.

## Reproduction

Set LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN, RUST_TREE,
CARGO_TARGET_DIR and LASER_CACHE_DIR. Use the pinned Rust toolchain.
Build outputs go in the Cargo target. Keep its parent short enough for
Unix socket paths. No browser package is fetched. On Linux the runner
can link the exact cached TypeScript tools into scratch.

- `./check.sh replay` runs the frozen tests on all three Laser arms.
- `./check.sh replay-calls` adds the frozen 443 call observations and
  wasm32 execution. It also runs without an Exact3 source tree.
- `./check.sh k-only` adds both Lean builds, wasm32 execution and
  targeted mutations.
- `./check.sh differential` also compares optimized directory code
  with the original module. It writes transport_k/portable.json in
  the target. Only the full invocation runs the linked package checks.
- `./oracle/sweep.sh client directories absolute` runs the default seeded
  kmutate sample for each implementation and saves TSV files in the
  target. Each file uses at most two jobs. The normal check verifies
  the recorded hashes. See AUDIT-RESPONSE.md for the sweep conditions.
- `./check.sh` includes the controls, the installed adapter, the five
  test binaries and the explicitly ignored browser lease. It writes
  transport_k/evidence.json in the target. Stock and linked runs must
  agree on every named outcome in exact-session. All required targets
  must pass. Matching baseline failures leave rung3.ok false, even
  when the differential succeeds. Bench output is transport_k/bench.json.
  The additional registry run compiles the original leases.rs with
  the K registry from session/host and runs all four cases.

The harness copies original sources and adds fixture targets only in
scratch. It removes its temporary capture target before the unfiltered
package runs. The installed adapter replaces both Rust modules. The
binding probe separately skips each call and replaces its result after
execution. It includes all generated owner methods used by the adapter.
These probes are excluded from the linked suite. The generated
client example writes a binary transcript with length-prefixed UTF-8
fields. A byte comparison checks the full result of one million calls
against stock before reporting the digest. The directory generator
runs a million seeded pairs across eleven operations. It also checks
one million simulated prefix walks and one million socket fallbacks
on invalid paths. Standalone and installed probes require each of the
eight directory entries to use the result of its K call.

## Size

The three implementation files total 627 lines of K. The Rust adapter
has 707 lines across three files. The oracle's other Rust sources,
including the binding probe and benchmark, total 1,121 lines. These
counts exclude generated bindings, the unchanged base snapshot and
Rust fixtures. Test helpers use 519 K lines, 1,186 Python lines, 17
JavaScript lines and 39 shell lines including the entry points.
The supplementary registry test vendors the host group's unchanged
354-line installer and 195-line Rust lease adapter. It uses only the
installer's lease transform. Five more snapshot 007 providers support
the registry. All adapters, runners, probes and vectors are scaffolding
and receive no source credit.
