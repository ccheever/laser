# Vulkan compile workers and pipeline cache

The lead owns this group. Only the coverage ledger records implemented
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
