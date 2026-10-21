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
The explicit snapshot loop copies registration handles in delivery order.

[observed] `laser check examples/subscription/client.lsr
examples/subscription/tests.lsr` passes. `laser run` of a package containing
only those files passes. All ten tests pass. They cover registration order,
repeated updates, late completion, A closing B, old generations, ended scopes, explicit
completion retirement, independent shared-listener registrations and generation
changes during delivery, and retention at the pending point and after drain.

[observed] A directory argument includes every `.lsr` below it, including
intentional negatives. `laser test examples/subscription` runs all ten positive
tests and reports the independent negative diagnostics beside them, exiting 1.
Tests with an invalid or incomplete checked closure report `incomplete` before
execution. To get a clean package pass, copy `package.json`, `client.lsr` and
`tests.lsr` into an isolated directory. No manifest exclusion rules have been added.
The negative corpus runner
executes all ten counterexamples with verified passing expectations. The orphan
cycle fails the run through its after-drain census. The no-op mutator returns
successfully but prints the wrong post-state digest. The reversed listener must fail its test.
The late-completion negative explicitly cancels the task, releases its host
completion later and checks the `retire` trace.

[observed] The CLI integration test pins four retention records: baseline has
2 reachable objects; pending has 10 with one operation whose named fake root set
retains exactly a buffer and token; after the subscription block it returns to
2; runner drain leaves 0. All four have zero orphan cycles. Client and scope
bindings are still live at the pending point, so total reachability includes
them. The child ends before the pending census; the later completion emits
`retire` with `completed-after-close`. Task close requests cancellation and
detaches synchronously; the scope owns later joining. The CLI session integration suite also requires the unsubscribe test to pass,
checks pending and drained census points, and verifies reset fences and copied
observations. Live `step`, `clock`, `state` and `retention` requests require the
current response's `generation` after execution begins. Evaluation defaults to
the package-root module (`module: ""`); named modules are package-relative dotted
directory names. The paired session file retains proposed request spellings;
the integration test adapts them to the implemented protocol.
