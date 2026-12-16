# Session data experiment

## Mutation cell baseline

Workload defined in oracle/cells.rs before measuring. Time one million
addresses per arm in nanoseconds, alternating order, nine pairs. Require
the same checksum. The Rust comparator is the unchanged private function
from data.rs compiled with rustc -O. K includes the generated ABI call.
The first 220 addresses use the two table sizes in data_work_tests.rs
as both base and count. They exercise address calculation in isolation.
All nine replay batches passed. A three-cell stride failed every batch.
Neither arm allocates in the loop. baseline.json records combined process
peak RSS and raw samples. Both sample ranges vary widely on the shared
host. No speed or memory parity conclusion. The session integration
remains outstanding.
