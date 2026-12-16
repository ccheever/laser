# Gestures integration

The release libraries are libgestures.a and libmotion.a under the group
scratch tree. Motion uses the applemotion prefix. The ABI accepts a
synchronous row visitor from either snapshot implementation. Node zero
and u32 maximum are valid. A display tick uses the u64 maximum.

## For the lead

The gesture owner now imports the published hook operations, queue
loans and reorder collector. The haptic projection uses 103 and the
visitor uses 310. The queue helper is staged as gesture_loans.lsrk.
The provider lends typed motion events by zero-based ID. The owner
records all IDs with the loan tag bit and keeps only one pending copy.
The reorder visitor owns its K row and text arenas until projection.

The remaining requirement is a typed exact-motion event batch view
whose lifetime is tied to the owner until the next publish or drop.
AppleGestureLoan supplies a numeric payload ID. The Rust method must
still lend &[GestureProgramEvent], including string-bearing commits.
The current native owner binding cannot return that borrow. The
numeric reproducer is repro/event_loan.lsrk. The adapter also invokes
the foreign visitor and query pointers. These are runtime callbacks,
outside the closed set of K function parameters.

The two requested snapshot_tests.rs cases both passed with the original
visitor and live session snapshot. The tests reached covered list refresh,
the pointer path and overlay sampling through the gesture facade and K
motion. The dependent image consumer also passed. Use oracle/dependent.py
after the group build and motion facade stage to run just these six cases.
The isolated test uses the original Rust snapshot provider. Combining it
with the lead's snapshot adapter is a separate integration check.

On 3214567e, Cargo ran all 47 session unit tests successfully with
exact_native and gestures. Both snapshot cases passed in that suite.
Cargo also passed the original gesture_reorder_abi consumer by itself.
The full images lib tests fail to compile in unchanged input_order_tests
and navigation_tests. The complete inputs suite passed 58 and ignored 2.
The two Swift checks failed on stock and adapted trees. See research.md
for package results. The full suite is still blocked. The group gate checks stock failure parity.

The K store keeps an AppleGestureFrame for each event and copies each
commit's bytes to the pending queue before publishing the provider
loan. The original provider Vec is retained until the next batch or
drop, as requested. No frozen record changes are needed.

Use sample_limit(name) in oracle/seams.py when checking the group
TSVs. The two edited files use 40 faults each and the other four keep
their 24-fault results on this compiler. The group runner checks the
pin and content digests. Please run the additional gesture Wasm client
as a separate replay in scratch. Appending the lead client to the
mutation inputs changes every fingerprint. The bounded owner and fast
subset modules do not export the lead-only allocation probe.
