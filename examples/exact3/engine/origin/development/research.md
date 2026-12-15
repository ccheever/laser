# Development engine port study

## First slice

The [oracle](oracle/vectors.rs) recompiled the Notes fixture before and after
the opacity edit. The same node traced to line 14 and then returned the
changed-source refusal. K compared the complete encoded plans, with a length
guard before dynamic `eq_at`. The helper has no heap or continuing state.
Seven boundaries and 24 seeded pairs brought the slice to 33 checks on each
arm. Two targeted faults and five generated faults were rejected.

The [first baseline](oracle/first-bench.txt) measures equality only. It
includes the K binding and excludes compilation and plan encoding. Across
13 pairs K's median elapsed change was −38.6%. Resident sizes reached
2,312 KiB on each side. The Rust controls varied even between adjacent
processes on this shared host. These samples establish no shipping advantage.
