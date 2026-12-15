# SVG parsing experiments

The first vectors replay the seven inline sniff inputs plus malformed,
seeded and 4096-byte boundary cases. The early direct eq_at version failed
46 of 53 tests, including empty input. A guarded prefix comparison fixes
the trap. Snapshot 002 supplies base_scalar, base_validate and base_find.
The planned baseline compares alternating batches of the same XML header
probe on optimized Rust and K and reports process RSS including the driver.
