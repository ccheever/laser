# Clock evidence limits

K computes display target phase, observation acceptance and wake requests, run rearming and terminal poll handling. The oracle compares against the unmodified State and worker polling functions including their wake count, retained error and update fields. Timestamps and rates are integers.

FrameExecutor startup, retirement and deadline cases require the full queue and a real or injected update source. Hardware callbacks use Android Choreographer and ALooper. Darwin does not compile the crate library with frame-pacing, so the original integrated cases do not execute here.

The host check is reproducible from the Rust workspace with the command in
README.md. Only the rows with measured K comparisons receive rung 2.

The Rust reference uses u128. For a nonzero u32 rate, a full elapsed
second exceeds the threshold regardless of phase. The remainder of the
elapsed nanoseconds modulo a second, multiplied by that rate and added
to the carried phase, fits u64. Tests include u64::MAX, rate boundaries,
both sides of a rounded slot, regressions and the fourth missed event.

## Target phase baseline

[Raw alternating samples](oracle/phase-samples.txt) compare the original
State::target_phase against the generated ABI in optimized builds. One warmup
and nine measured pairs agree on all checksums. Neither inner loop allocates.
The 120-byte Rust State also holds unrelated fields. The 48-byte K loan
only holds the phase operation. These sizes exclude stack temporaries and
do not measure integrated memory use. On this loaded machine both series
show large outliers. No inference of parity follows.

## Callback handoff

The additional Rust probe calls the original private State and UpdateSink.
It records 141 before and after loans including the regression inputs,
stale requests, backlog and a deterministic seed. All 15 tests passed on
three native arms and Wasm. The fault wake bit in the capture is an
expected policy assertion because the park token has no query operation.
The adapter test is needed for live synchronization. The getter cursor
separates querying from publication, including a second run check.
