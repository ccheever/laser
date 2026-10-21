# E_ASYNC_STALLED

A batch Pilot run has unfinished tasks, but none can run. A task may be
waiting for a fake network response or for simulated time to advance.

Supply the scripted completion with `net.respond` or `net.fail`, or advance
the fake clock. Yield so the task can submit its operation before releasing
its completion. Check that every spawned task can finish or acknowledge
cancellation before its scope closes.

A retained session reports a parked evaluation as `pending`; use `clock`,
`step`, or another evaluation to deliver the missing input. Batch runs have
no later request to supply it, so they report this trap.
