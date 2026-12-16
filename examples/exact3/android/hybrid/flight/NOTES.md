# Publication handoff

## For the lead

Keep the frozen AhFlightState layout. The scalar ABI now exposes
ah_flight_drive for commands and ah_flight_step for queries. Please
update the parent mapping for acknowledge_in_flight to drive 5 and
take_and_acknowledge_delta to drive 8. The latter issues copy 43,
then settles internally. Session storage in the scratch adapter uses
one 18-word loan in place of the flight enum, next sequence, recovery
bit and two fault switches. Theme notifications still come from the
existing session field. No change to types.lsrk is needed.

The flight join now consumes the shared frame, error, visits, rows,
invoker, membership, face, accent and flag interfaces. The dialog
adapter lends the invoker view and owns the modal stack and projection.
The delta frame dereference lends ah_buffer_view at zero. The media
adapter clears the live sets. Popped visits are published directly.
Rows still supplied as a Rust Vec of roots use a one-row directory.
For K-backed feature caches, pass each returned request to its
writer or ah_flight_reset_bank. Request 13 always belongs to dialogs.
The other groups' Rust maps still need their own storage conversions.
No change to any sibling source or release list is required.

The two device files have partial host input coverage. Keep them
below replayed until both original APK tests run on a real Android
host. Cargo reports no downstream package. Keep the group at rung 2.
