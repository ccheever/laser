# SVG parsing experiments

The first vectors replay the seven inline sniff inputs plus malformed,
seeded and 4096-byte boundary cases. The early direct eq_at version failed
46 of 53 tests, including empty input. A guarded prefix comparison fixes
the trap. Snapshot 002 supplies base_scalar, base_validate and base_find.
The planned baseline compares alternating batches of the same XML header
probe on optimized Rust and K and reports process RSS including the driver.

## XML and sizing

The open stack is threaded through the start events. Raw names remain in
the validated source. Attribute and body text use a second contiguous
UTF-8 buffer since references cannot expand. Reusing the output as the
stack makes a failed call cheap to discard. The first implementation of
the loop over six-word rows failed Lean on the quotient bound. A local
count works. Fixed-width shared records alone cannot remove the join,
since num returns records and Wasm requires one module.

The 53 XML vectors compare every event, line, field, error and both flags.
The 32 sizing vectors check presence and float bits. Six large style
fixtures and the uncapped seed run via the unmodified Rust tests. A small
private budget exercises overrun and retry under Pilot. The K exact-num
files are unchanged. The native adapter borrows XML only for the call and
allocates Rust Strings when exposing the result. It doubles the rows and
retries on insufficient capacity.
