# Vulkan compile workers and pipeline cache

This group owns the nine rows in coverage.csv. The ledger distinguishes source ownership from test coverage. The
exchange types come from ../shared.lsrk and the lead's shared modules.

| Rust item | K call | Ownership |
|---|---|---|
| ThreadJoin and collect | gv_join_step | One state loan per handle. K requests direct join, spawn, receive and release. The host holds raw handles, clocks, channels and thread wakeups. |
| Kept, Task, MOST, Tally | gv_workers_step | K owns growth, the seven-thread cap, the queue of task tickets, fallback, waiting and shutdown. The host holds callable objects and synchronization primitives. |
| Launch, RUN and Kit | gv_launch_step and gv_warming_words | K counts registered entries, selects warm-up work and describes shader code. A generation retains the kit until worker joins finish. |
| Compiler, Dealt, Made and pipeline feedback | gv_pipeline_step | K decides cache use, ownership transfer, partial cleanup and sticky loss. The host calls the Vulkan entry points. |
| PIPELINE_CACHE_LIMIT, room and refusals | gv_cache_room and gv_cache_message | K bounds the envelope and writes refusal text into a caller loan. |
| read_saved_pipeline_cache | gv_cache_read | The caller retains the file. K directs metadata, limited reads and a one-byte probe at the limit. |
| key, seal and open | gv_cache_seal, gv_cache_length and gv_cache_open | K writes the device key and digest and admits only matching records and driver headers. |
| PipelineCacheReport and warm | GvCacheReport and gv_cache_warm | Queue holds the counters. K decides warmth from loaded bytes and whole-pipeline hits. |

## Interface detail for the native overlay

The names below include crate-private and test-only APIs.

| Rust owner and items | K implementation and publication boundary |
|---|---|
| Kept::grow, count, warming, whole, run, leave, end, end_by, wait_for_closure, tally, refuse_join_spawn, Drop and Tally::read | gv_workers_step owns counters, FIFO offsets, cancellation and pending starts. Atomic views publish the five counters. The join fault goes through gv_join_step. |
| ThreadJoin::new, refuse_spawn and collect | Zeroed join state and gv_join_step. A timeout retains the helper receiver. A start failure restores the handle. |
| Launch::open, warm, registered, keep, end, abandon, kept and kit | gv_launch_step and gv_launch_register own the registration threshold, displaced kit mask, join and abandonment decisions. Rust binds each requested object to its native owner. |
| Kit::new, job, task and Prepared::warm | gv_launch_step, gv_warming_words, gv_warming_job, GvWorkersCompiler::schedule and dispatch, and gv_pipeline_step. Only the generation owns the shader handles. Tasks borrow them through collection. |
| Compiler::new, create, warm, live, turn and Made::drop | gv_pipeline_step and GvWorkersCompiler own dispatch, ordered partial releases, loss, counters and the turn barrier. Rust holds the device entry points and Arc lifetime. |
| Dealt (fault, panics, feedback, turn), Turn, Returned::drop, Context::compiler, deal_pipeline and spawn_fault | The test trace supplies scripted values. The K compiler starts each batch, directs injection, waits and signals. Rust supplies unwind and yield primitives. |
| Calls::begin and end, meet, made, Call (thread, nanos, cpus, beside, warm), cpu, Context::pipeline_calls, pipeline_call_ms, meet_pipeline_calls | The compiler owner records calls in completion order and counts overlap and frame time. Rust supplies opaque thread identities, CPU observations and monotonic clock readings. |
| Context::warming_lost, deal_warming, warming_calls, live_pipelines, own_pipeline, released_pipeline and cache_data | Compiler deals and gv_pipeline_step own loss, count, transfer, release and buffer size decisions. Rust dispatches the requested Vulkan operation. |
| too_long_to_save, refused_by_driver, PipelineCacheReport::{loaded, refusal, created, reported, hits, stage_hits, warm} | gv_cache_message and gv_cache_warm. The report is the queue's value. The queue and objects groups update feedback outside this module. |

## Calling the worker owners

Start with zeroed storage. Pass opaque loans back unchanged. All requests
here are local to their owning call, under the queue lock or with exclusive
access to the job. The eventual asynchronous queue must associate them
with a generation and a fresh ticket before issuing an external operation.

* gv_workers_step takes 14 u64 words. Operations 1 to 4 handle growth and
  spawn completion. Give the tail of a batch with 5. A kept worker takes
  with 6 and finishes with 7. The caller takes with 8. Use 9 to close,
  10 to request the next join and 11 after collection. See kept.lsrk for
  the remaining queries. Keep closures at K-issued indices.
* gv_join_step takes two u32 words per thread. A timed-out collection keeps
  the receiver alive. The host must neither forget it nor join it twice.
* gv_launch_step takes nine u32 words. Open with 0, supplying placed and
  legacy in flag bits 0 and 1. Operation 1 explicitly warms a cold device.
  Each attempt resets its own kit failure. Operation 10 receives the
  compiler's sticky loss state even after a later kit build succeeds.
  Answer requests 1 through 6 with operation 2 and the exact request
  number. Each completed partial release precedes the next request. Use
  gv_launch_register for a native registration count. Use 4 to retry
  growth, 5 to check the whole pool,
  6 and 7 to end it, 8 to transfer it to the abandoning generation and
  9 to release a joined kit. Recovery may repeat the end or abandon a
  joined kit before release. Use 10 to observe sticky loss and 11 before
  consuming another registration iterator.
  gv_warming_words writes 63 vertex words or 66 fragment words.
  gv_warming_job transforms four native handles into a 28-word descriptor.
* gv_pipeline_step takes six u64 words per call and four shared counters
  under a short host lock. Release the lock before invoking the driver.
  Use a distinct ticket and storage for each concurrent job. A successful
  create returns 10. Drop or transfer it, then report actual release.
  Size and payload queries are separate. An oversize result never requests
  allocation. Event 9 observes destruction of a transferred frame pipeline.
  See pipelines.lsrk for the flag and request numbers.
* GvWorkersCompiler in owner/ is a separate native owner per device compiler. It
  loads prepared, compile_turn, native_result and context from shared.
  Begin a batch before dealing turns. A first guard signals its own batch
  on drop. Use flags to decide cache and injected results, begin to reserve
  a unique ticket before native work, reply to save the outcome before
  any partial release, finish to publish one receipt and observe to record
  warming loss. Successful pipelines stay in the K product arena until
  claim consumes the ticket on drop or transfer. Made retains only a
  ticket and its compiler reference. In test mode meet and waiting gate the
  dispatch. Read completed probes with count and read. The driver runs
  outside the mutex. No K loan escapes a call. Generation identity is the
  compiler instance, kept alive by Arc through the last job.
  To enqueue a warming task, schedule a four-word loan of vertex,
  fragment, layout and optional pass handles. Return the K-issued ticket
  to dispatch with run set to 1 and four output words. On cancellation
  pass run 0 and an empty output. A ticket expires in either case. The
  same compiler issues unique tickets for the queue and driver jobs.
  The six units in join.txt retain the portable host ABI.
* gv_cache_read takes five u64 words per open file. A reply at the limit
  still needs a probe. gv_cache_seal and gv_cache_open take four identity
  words and a 16-byte UUID. A successful open borrows the bytes from index
  40 up to the digest at length minus 32. gv_cache_message writes a UTF-8
  diagnostic into a loan of at least 256 bytes plus the OS error bytes.

## Checks

Source the lane environment and run the following from this directory.
The checker also accepts RUST_TREE pointing to a standalone Exact3 pin.
Builds use the supplied LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
K_PIN, EXACT3_PIN and CARGO_TARGET_DIR. In evidence.json, $W denotes
the vulkan_workers staging directory under CARGO_TARGET_DIR.

| Command | Scope |
|---|---|
| ./check.sh | Rebuild, capture Rust answers, compare committed vectors, replay on three builds and wasm32, verify bypass and mutation results and write evidence.json. Compare Linux suite results on the stock and five-file overlay trees. On Darwin, report each unavailable integration stage as not run. |
| ./check.sh integrated | Require success in the actual Vulkan, corpus, census and parity runs. Missing platform prerequisites fail this gate. |
| ./check.sh test | Build and replay the K tests without harvesting Rust inputs. |
| ./check.sh mutations | Verify input hashes and publish missing or changed campaigns to oracle/sweeps.json. Each result retains its compiler identity. |
| ./check.sh bench | Print seven fresh process pairs and replace baseline.json with elapsed time and Linux peak RSS. |
| ./check.sh record | Regenerate the committed Rust captures deliberately. |

The checker discovers the K calls in oracle/adapter and compiles paired
stock and adapter probes. For each call it checks a normal answer and a
completed call marker, then challenges one result or transition. If the
visible answer stays unchanged under that challenge, the check fails.
Separate controls skip K or discard the challenged answer after the call
and substitute the result from the live stock process. The generated
owner's nanos accessor serves the meter oracle only.

The 64-bit Linux and Darwin cache harnesses both require a successful
cache_wide_length test. Cargo supplies the dependency paths. The Linux
CPU sampler needs rustix. The Darwin sampler returns no CPU value.
The Vulkan crate gates its library out on Darwin. The default check
reports all eight integration invocations as not run there and the
integrated gate exits unsuccessfully.

The differential command records identical host failures and keeps
rung 3 false. It rejects mismatched test outcomes and unexpected errors.
The full device suites require SPIRV-Tools 2025.1, a Vulkan driver and
the requested validation layer. See REPORT.md for the attempted runs.

## Physical size

The ten local production K files total 1,030 lines. The adapter has
1,225 Rust lines including the cache fragment. The remaining oracle has
1,781 Rust lines, 726 K test lines, 1,141 Python lines, 27 C lines and
23 shell lines.
These figures exclude captures, generated bindings, the nine-line host
diagnostic reader and shared providers.
