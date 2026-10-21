# Subscription oracle

[observed] This M0 program implements LLP 0001.002 §17.1 with the line protocol
`seq=3\nrow=a\nrow=b\n`. Decode allocates in scratch; `promote` copies retained
rows out. `create_client(scope, net, clock, origin)` obtains one origin-bound
`HttpClient`. Watch queries are paths and each observation calls `get`.

Each observation owns a distinct Registration and Task. A Listener is reusable
across queries. Delivery copies registration handles, then rechecks generation
and the registration's open flag before every callback. Closing a subscription
detaches its callback and closes the task; the scope owns eventual drain.
RegistrationGuard handles scope cancellation and old cleanup cannot remove a
replacement watch.

[observed] `write(client, own key, own body)` returns
`Future<Result<Receipt, OpError<NetError>>>`. The key is an origin-relative
path. When polled, the future adds an entry to `state.pending` and posts the
body. A monotonically increasing generation distinguishes concurrent writes,
including repeated keys. PendingGuard removes only that entry on task cleanup.
Removing it does not discharge an Unknown outcome: the caller owns the
Unresolved resource until resolution, transfer, or explicit acceptance.

[observed] The **15 positive tests** include ten subscription lifecycle tests
and five write tests: committed reply, certified failure, lost acknowledgement
accepted with a reason, transferred to an externally owned Resolver and drained
after Committed, and resolved directly. The committed and failed tests observe
pending state before reply and its removal afterwards. The accepted case emits
censuses before and after discharging the obligation.

Reproducible checks:

```sh
./target/debug/laser check examples/subscription/client.lsr examples/subscription/tests.lsr
cargo test -p laser-cli --test cli oracle_suites_pass_and_subscription_pins_pending_and_drained_retention
cargo test -p laser-cli --test conformance subscription_negative_corpus
cargo test -p laser-cli --test iteration2
```

[observed] The oracle integration test copies only `package.json`, `client.lsr`
and `tests.lsr` to an isolated package and requires all 15 tests to pass; it also
runs all four key-encoder tests. Directory test discovery intentionally includes
negative files: `laser test examples/subscription` runs all positives but exits
1 for the independent counterexamples. No exclusion rule was added. A clean
copy of the three positive package files is required for a successful standalone
`laser test` command.

[observed] All **12 negative fixtures** pass their expected outcomes through
the conformance runner. Dropping Unknown reports `E_RESOURCE_UNCLOSED`.
The cancelled-write counterexample submits a post, cancels its waiter, observes
Unknown and explicitly accepts it, retires the late completion, then fails its
incorrect `not_sent` assertion. Unreachable cycles now succeed with the census
pinned. The no-op mutator's byte output remains distinct from the real mutator,
and the deliberately reversed listener still fails.

[observed] The CLI pins the subscription retention counts at 2 reachable
objects initially, 10 while one retired read still owns a buffer and token,
2 after the block, and 0 after runner drain, with zero unreachable cycles.
The child ends before the pending census; later completion reports
`completed-after-close`. Queries for observe, Subscription.close, perform_write
and write expose storage, capture/ownership facts, caller obligations, and
source-linked tests. Query test evidence remains `not_run`.

[observed] Live-pipe session tests verify pending/drained censuses, copied
observations and reset generation fences. The paired session file remains a
proposal adapted by those tests. New session fake installation is still refused
atomically; language-level fakes exercise the new write, Random, Env and Fs APIs.
