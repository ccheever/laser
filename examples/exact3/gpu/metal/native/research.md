# Native operations

The first slice compiles the original write, read, read_bytes,
private_buffer and compute_set_bytes functions unchanged against a
scripted buffer. The storage is initialized to a nonconstant pattern
so that an off-by-one pitch or a read of padding is observable. Out of
range inputs record Rust assertion failures. A separate refusal is
recorded when a requested allocation returns nil. The harness includes
the full unsigned range for offsets and limits, exact inline thresholds,
zero pitch and empty transfers. A five-word K job determines output
capacity and emits one offset and row width per request. K holds no
pointer to a native object. The host retains the buffer during the copy.

With compiler 2f0700f0 this slice passed 24 tests on all three builds
against 271 observations with seven targeted faults rejected. The
host still handles map lifetime and pointer access. This fixture
establishes byte selection and admission, with no evidence about actual
GPU synchronization until the integrated run.
