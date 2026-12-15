# Port notes

The scan corpus combines all eight strings in the three inline tests, eight
boundary strings and 32 LCG cases. The three Laser arms match the ordered
triples. K validates UTF-8 and writes offsets. Caller projection materializes
owned strings if required. The paired scan workload compares complete offset
arrays after each call. See oracle/bench.json for six pairs and process RSS
in KiB. Rust constructs its public Vec of owned strings first. K avoids
those allocations. This cost difference and the coarse RSS resolution mean
the measurements cannot establish parity for the integrated tool.

The diagnostic pool and UTF-8 helpers come unchanged from the local diag
experiment. Base snapshot 001 supplies text and vectors. cli/op has an
interface only. No compiler edits or independent reviews.
