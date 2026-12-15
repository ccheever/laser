# Loader experiment

The first workload is 4096 calls to sha256_prefix_8 on the same 1024
bytes. Alternate optimized builds in one process, compare checksums and
keep the raw nanoseconds after two warmup rounds. Record process peak
RSS and generated stack use. No adoption threshold is tested here.

Base snapshot 002 supplies SHA-256. K allocates the stack block and
returns little-endian prefix bits. The Rust oracle reads the abc input
from the inline test and adds padding boundaries with seeded content.

The first 12 vectors passed O3, sanitizers, Pilot and Wasm32. Both the
offset and constant-input mutations failed. Lean approved 127 of 142
sites. The whole Rust baseline passed 87 cases with two ignored by default.
[Raw pairs](oracle/bench.csv) show noise and frequent K losses. Peak RSS
was 2092 KiB combined. Clang stack estimates were 56 bytes for the prefix
and 344 bytes for base SHA-256. No parity or integrated cost claim.

Vendored plan (including frozen types), num, model, route and location
sources are unchanged from 471fed02. The plan lane still lists launch_set
as untouched. Engine API has no K implementation here.

EXLS validates the row after reading its binary shape so truncated
input wins over method and URL refusals. The writer measures and checks
all rows before publishing the first byte. 199 more vectors compare
error categories or successful wire bytes. A column descriptor avoids
persistent borrowed strings. The full manifest still needs plan selection.

K selects fault rows, decrements counts, saturates deadlines, orders
three queues and identifies release, discard and teardown actions.
Loaded owns merged history positions, prefix and tail prune boundaries,
and reindexing after refusal. The host still carries opaque Rust values.
The first replay incorrectly reported two parked cases as waiting.
The observer now distinguishes parked and waiting on later settle calls.
222 tests passed across four executions, with eight mutations refused.
The nine fault vectors project selection and scheduling from cases.toml.
The history vector compares repeated refusal and pruning with Loaded.
A first hybrid run of the 87 default loader tests passed with K history
and faults. The coordinator and launch remained Rust at this checkpoint.

The cache and coordination slice added twelve matched two-request traces.
The oracle compares duplicate verdicts and subsequent cache, SWR or wire
dispatch. 234 replay tests passed and ten mutations failed. The cache uses
intrusive recency links for constant victim work, linear canonical-key
lookup and a retained key pool. Scanning waiter slots and rotating held
responses may regress throughput. Key storage is outside the Rust
body-plus-header cap. A loader closes the book and its payload handles.

A first integration run failed two tests. Shrinking the waiter backing
when another loan grew lost a live waiter (BoundsTrap). Growth now
preserves the full high-water extent. The late-reply seed aborted twice
and now detaches the cancelled ticket. The next run passed the loader and
exact-apple-inputs default suites, with launch still supplied by Rust.
