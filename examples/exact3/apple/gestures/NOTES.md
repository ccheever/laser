# Gestures integration

The release libraries are libgestures.a and libmotion.a under the group
scratch tree. Motion uses the applemotion prefix. The ABI accepts a
synchronous row visitor from either snapshot implementation. Node zero
and u32 maximum are valid. A display tick uses the u64 maximum.

## For the lead

No shared record change requested. The foreign visitor, live session
snapshot and image snapshot all reached motion through the visitor loan.
The request cursor is per session, with operations 310 (visit), 311
(query), 312 (handle), 313 (commit), 314 (offset) and 315 (target). K retains both
pending queues in AppleGestureStore. The Rust facade projects the typed
event slice and descriptors and supplies temporary columns. See research.md.

The two requested snapshot_tests.rs cases both passed with the original
visitor and live session snapshot. The tests reached covered list refresh,
the pointer path and overlay sampling through the gesture facade and K
motion. The dependent image consumer also passed. Use oracle/dependent.py
after the group build and motion facade stage to run just these six cases.
The isolated test uses the original Rust snapshot provider. Combining it
with the lead's snapshot adapter is a separate integration check.

On 335a4d45, Cargo ran all 47 session unit tests successfully with
exact_native and gestures. Both snapshot cases passed in that suite.
Cargo also passed the original gesture_reorder_abi consumer by itself.
The full images lib tests fail to compile in unchanged input_order_tests
and navigation_tests. The complete inputs suite passed 58 and ignored 2.
The two Swift checks failed on stock and adapted trees. See research.md
for package results. The default check remains red and records all runs.
