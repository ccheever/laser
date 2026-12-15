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

The joined library now drives the map of padded rows and choice of
private allocation in the disposable GPU workspace. The unmodified
Metal and painter suites passed 247 and 60 tests respectively. Two
negative controls return before the first read request or first scratch
request. They reproduced failures in
`texture_upload_spans_two_staging_runs_with_padding` and
`steady_indexed_indirect_frames_make_zero_allocations` respectively.
