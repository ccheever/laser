# Subscription oracle

[observed] This M0 program implements LLP 0001.002 §17.1 with the line protocol
`seq=3\nrow=a\nrow=b\n`. The sequence is a nonnegative i53, row keys are
nonempty UTF-8, and the final newline is mandatory. Decode allocates in scratch;
`promote` copies retained rows out of the region.

Each observation owns a distinct `Registration` and `Task` in its
`Subscription`. A `Listener` is reusable across queries; closing one
registration clears only its callback copy. Delivery copies the registration
handles into a temporary list, then checks both watch generation and the
registration's open flag immediately before each callback. A closing B or
changing generation suppresses B in the same delivery.

`Subscription.close(own self) ! {io}` disables and detaches its registration,
then closes the task. The spawning scope owns the eventual drain. A task-local
`RegistrationGuard` handles scope cancellation. Empty watches are removed;
old cleanup is fenced before a replacement can be installed. Closed entries
remaining in a live watch hold empty callbacks and are excluded from counts.
The explicit snapshot loop avoids Pilot's currently unsupported `clone`
dispatch without changing the delivery order or sharing behavior.

[observed] `laser check examples/subscription/client.lsr
examples/subscription/tests.lsr` passes. `laser run` of a package containing
only those files passes. Its ten tests produce nine passes and one trap:
`retention census at pending point and after drain` reaches unsupported
`trace.census`. The nine passing tests cover registration order, repeated
updates, late completion, A closing B, old generations, ended scopes, explicit
completion retirement, independent shared-listener registrations and generation
changes during delivery. Heap-retention correctness remains unverified.

[observed] A directory argument includes every `.lsr` below it, including
intentional negatives. To run the positive package, copy `package.json`,
`client.lsr` and `tests.lsr` into an isolated directory and run `laser test`
there. No manifest exclusion rules have been added. The negative corpus runner
executes all ten counterexamples: nine verified passing expectations, one
unverified orphan-cycle census. The no-op mutator returns successfully but
prints the wrong post-state digest. The reversed listener must fail its test.
The late-completion negative explicitly cancels the task, releases its host
completion later and checks the `retire` trace.

[observed] Two Pilot limitations matter for integration: `trace.census` is
missing, and current task close suspends to join even though its prelude
signature is synchronous. The source follows the pass-2 contract; these runtime
gaps are recorded in `REPORT.md`. The paired session script remains unverified
because the public Pilot session API is absent. Pending operations must retain
only their buffer/token before completion; after drain the census must return
to baseline without orphan cycles. Listener counts alone cannot establish that.
