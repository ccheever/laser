# Supervised worker

[observed] `./target/debug/laser test examples/worker` passes four tests:
stateful successful calls, restart after partial mutation, escalation after
repeated faults, and an expired fault window. All clocks are fake and no
host network or filesystem is used.

[inferred] `supervise` owns one child and a finite batch of requests. The
last good initializer starts total at 10; a restart reruns it and discards
faulted state. Negative requests mutate then trap. The supervisor restarts
below the configured fault threshold and stops the batch at the threshold.
Its window is anchored at supervisor start, resets on the first fault at or
after expiration, and counts faults rather than successful calls. A zero
window expires at every fault; a zero threshold escalates on the first fault.
Abandoned recovery IDs, if present, are returned in the report and trigger
immediate escalation. They are never silently treated as resolved.

[observed] The child uses the fixed synchronous handler contract. The tests
exercise no outstanding child I/O or lost acknowledgements. The separate
`tests/conformance/instances/pending_fault.lsr` remains an unverified
acceptance input because it needs an async handler; see the root `REPORT.md`.
Pilot's separate World and thread are not a native subprocess guarantee.
