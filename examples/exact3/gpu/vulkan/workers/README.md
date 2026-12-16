# Vulkan compile workers and pipeline cache

This group owns the nine rows in coverage.csv. Only the coverage ledger records implemented
claims. The target division of responsibility is below. All exchange
records come from ../shared.lsrk.

| Rust item | K call | Ownership |
|---|---|---|
| ThreadJoin and collect | gv_join_step | One state loan per handle. K requests direct join, spawn, receive and release. The host holds raw handles, clocks, channels and thread wakeups. |
| Kept, Task, MOST, Tally | gv_workers_step | K owns growth, the seven-thread cap, the queue of task tickets, fallback, waiting and shutdown. The host holds callable objects and synchronization primitives. |
| Launch, RUN and Kit | gv_launch_step and gv_warming_words | K counts registered entries, selects warm-up work and describes shader code. A generation retains the kit until worker joins finish. |
| Compiler, Dealt, Made and pipeline feedback | gv_pipeline_step | K decides cache use, ownership transfer, partial cleanup and sticky loss. The host calls the Vulkan entry points. |
| PIPELINE_CACHE_LIMIT, room and refusals | gv_cache_room and gv_cache_message | K bounds the envelope and writes refusal text into a caller loan. |
| read_saved_pipeline_cache | gv_cache_read | The caller retains the file. K directs metadata, limited reads and a one-byte probe at the limit. |
| key, seal and open | gv_cache_seal and gv_cache_open | K writes the device key and digest and admits only matching records and driver headers. |
| PipelineCacheReport and warm | GvCacheReport and gv_cache_warm | Queue holds the counters. K decides warmth from loaded bytes and whole-pipeline hits. |

## Interface detail for the native overlay

These are the target interfaces. The ledger reports the evidence to date.
The names below include crate-private and test-only APIs.

| Rust owner and items | K implementation and publication boundary |
|---|---|
| Kept::grow, count, warming, whole, run, leave, end, end_by, wait_for_closure, tally, refuse_join_spawn, Drop and Tally::read | gv_workers_step owns counters, FIFO offsets, cancellation and pending starts. Atomic views publish the five counters. The join fault goes through gv_join_step. |
| ThreadJoin::new, refuse_spawn and collect | Zeroed join state and gv_join_step. A timeout retains the helper receiver. A start failure restores the handle. |
| Launch::open, warm, registered, keep, end, abandon, kept and kit | gv_launch_step owns the registration threshold, displaced kit mask, join and abandonment decisions. Rust binds each requested object to its native owner. |
| Kit::new, job, task and Prepared::warm | gv_launch_step, gv_warming_words, gv_warming_job and gv_pipeline_step. Only the generation owns the shader handles. Tasks borrow them through collection. |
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
  Answer requests 1 through 6 with operation 2 and the exact request
  number. Each completed partial release precedes the next request. Use
  3 for registration, 4 for retrying growth, 5 for checking the whole pool,
  6 and 7 to end it, 8 to abandon in place and 9 to release a joined kit.
  gv_warming_words writes 63 vertex words or 66 fragment words.
  gv_warming_job transforms four native handles into a 28-word descriptor.
* gv_pipeline_step takes six u64 words per call and four shared counters
  under a short host lock. Release the lock before invoking the driver.
  Use a distinct ticket and storage for each concurrent job. A successful
  create returns 10. Drop or transfer it, then report actual release.
  Size and payload queries are separate. An oversize result never requests
  allocation. See pipelines.lsrk for the flag and request numbers.
* gv_cache_read takes five u64 words per open file. A reply at the limit
  still needs a probe. gv_cache_seal and gv_cache_open take four identity
  words and a 16-byte UUID. A successful open borrows the bytes from index
  40 up to the digest at length minus 32. gv_cache_message writes a UTF-8
  diagnostic into a loan of at least 256 bytes plus the OS error bytes.

Run ./check.sh from this directory to build the library, run both native
hosts, compare fresh captures, replay with all three K builds, seed early
returns and run six mutation campaigns. The root also links the thread
tests to the joined library. Run ./check.sh test for K-only replay. Use
./check.sh record only to refresh the committed vectors deliberately.

## Physical size

Production K is 661 lines. The adapter under oracle/adapter is 483 Rust
lines, including the cache fragment. Other scaffolding comprises 1,141
Rust lines, 415 K test lines, 383 Python lines and 22 shell lines. These
counts exclude vectors, generated code and shared dependencies.
