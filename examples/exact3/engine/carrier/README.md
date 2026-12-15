# Engine carrier in K

This is the interface plan. See coverage.csv for current evidence.
Names below have the ec_ prefix. The caller keeps borrowed UTF-8, value
bytes and opaque host resources alive through the requested operation.
Only the owner of a transition may publish its response or release its handles.

| Rust public item | K operation and state owner |
| --- | --- |
| MARK, Asked { key, source, args }, Answered { key, reply } | mark, ask_line and answer_line own wire layout and framing. The host transports complete lines. |
| Adapter<D>, Adapter::answer | answer requests one query, handles bad arguments, errors and panic completions. The app owns D. |
| serve, serve_on | serve orders reads, calls, writes and flushes, stopping on EOF or failure |
| args_json | args renders one plan value or a decode refusal |
| Heard::{Answered, WriteFailed, Ended} | hear classifies output, reports writer errors and terminates the reader once |
| Carrier, start, ask, interrupt, end, Drop | process owns writer availability, shutdown, kill and reap order. Host owns OS pipes, child and thread primitives. |
| built, built_drawing, built_drawing_in | build selects the cache and cargo invocation. cache controls lock, recheck, staging, rename and cleanup. |
| drawing_module | source, package locate one implementation and package. Host reads and resolves paths. |
| patches | patches rewrites the crates.io path entries for the generated manifest |
| DrawingSource (reexport), serve_drawing | roster encodes the app's surface declarations |
| DrawWork<C>::Draw, Retire | work discriminant and opaque owned capability or recorder id |
| DrawCarrier<C>, start, start_checked, Drop | worker owns stop, executor and recorder transitions. The app supplies recording and checking callbacks. |
| room, post | queue owns capacity, reservation, retry, notification and terminal failure |
