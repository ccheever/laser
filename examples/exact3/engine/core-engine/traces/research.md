# Turn campaign observations

The launch point is gated by test and not exact_native. Library
tests also include internal seeded defects, so they run in debug
mode and keep their original assertions and counters. The four
ignored probes are selected with --include-ignored. The driver
requires a nonempty dispatch stream from each case.

Each turns.jsonl line contains a Rust test name, a table of packed
observations and a base64 sequence of byte indices into that table.
Equal calls share a table entry. Every occurrence is replayed in
order. The low bit selects post or revision. For post the next bits
encode capture, shown input, native submit mode, submit, nested
submit, raw clock refusal and general refusal. For revisions they
encode reveal support, held, open, ready, dialog eligibility, blocked
walk injection, routes and native dispatch. The high bits record the
requested steps as decimal digits. A provider failure can end a
revision after delta or freeze. The K harness compares the sequence
up to that response. It has no role in producing that response.

The native adapter must satisfy the original assertions, including
the refusal snapshots, cost bounds and fresh-session comparisons.
The differential result covers the two dispatch protocols. It does
not establish full K ownership of resource handling, layout, styling,
projection or the full engine.

The helper files without independent test functions are linked as
follows. actions.rs and actions/queues.rs compile the action_queue
fixture. The main campaign calls image before and after refused
turns, uses routes for the Routed variant and styled for Styled.
checks.rs selects the seeds implemented by defects.rs. Each helper
remains Rust and keeps its original census kind.

The observer initially inserted an assignment between a cfg attribute
and the raw clock test. Rust refused that with E0658. Keeping the cfg
on a local statement resolved the build. The K harness uses as_u32
to widen a byte index and named arguments for the two byte slices.

The 28 original cases produced 90,082 dispatch comparisons. All
46,688 posts synchronized the fence, queried raw clock admission and
general refusal and enqueued the event (1243). These inputs alone
would miss a post refusal defect. The engine group's protocol tests
exercise refusals separately. Revision polling stopped after checking
the session 24,696 times (2), requested the seeded blocked walk 24
times (23) and expired the inspector, built a delta, froze it and
returned the result 18,674 times (24678). Inverting session presence
failed 68 tests. Bypassing the raw clock check failed 67. The single
revision-only case was unaffected by the posting mutation.
