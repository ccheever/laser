# Gestures integration

The release libraries are libgestures.a and libmotion.a under the group
scratch tree. Motion uses the applemotion prefix. The ABI accepts a
synchronous row visitor from either snapshot implementation. Node zero
and u32 maximum are valid. A display tick uses the u64 maximum.

## For the lead

No shared record change requested. The foreign visitor, live session
snapshot and image snapshot all reached motion through the visitor loan.
The request cursor is per session, with operations 310 (visit), 311
(query), 312 (handle), 313 (commit), 314 (offset) and 315 (target). The Rust facade still supplies physical storage
and the typed event and descriptor projections. See research.md.

The two requested snapshot_tests.rs cases both passed with the original
visitor and live session snapshot. The tests reached covered list refresh,
the pointer path and overlay sampling through the gesture facade and K
motion. The dependent image consumer also passed. Use oracle/dependent.py
after the group build and motion facade stage to run just these six cases.
The isolated test uses the original Rust snapshot provider. Combining it
with the lead's snapshot adapter is a separate integration check.
