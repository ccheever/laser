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
