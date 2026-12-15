# Worker holds and post-slice control

K decides whether a debt-only probe waits and whether a bulk offer
must consult run space. It evaluates the log and space thresholds and
the reserved replay room. The maintenance controller counts held
turns, recognizes the transition out of service and chooses the flush
path. After a slice it requests the due probe, idle work, or a fresh
due result in order. A refused rest settles its original failure
without another probe.

The log, service cells and web handle remain in Rust. The adapter
performs each callback, stores the updated cells and propagates error
payloads. The browser debt path is external to this crate.
