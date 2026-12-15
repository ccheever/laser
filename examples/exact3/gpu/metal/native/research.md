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

## Encoder recovery

The second oracle compiles the original EncoderScope, Encoding and
FailedEncoding around scripted retain and exception primitives. The 192
traces cover explicit end and implicit drop, zero through two recovery
calls and every five-attempt failure mask. Both owners must be retained
together through recovery or, after a failed final close, quarantined.
The K transition precedes each SDK close, so an exception on direct end
can transfer control to the right drop state. The adapter holds the
native objects. A release build with no check sites prints
`Lean CheckIr (no sites)`. The first collector raised
`AttributeError: 'NoneType' object has no attribute 'groups'` for this
case. The collector now recognizes that successful result as zero sites.

The full mutation runs refused 75 of 75 limits and 121 of 121 encoder
faults with no timeouts. In the first limits run one change survived
(`job[0]=0` became `job[1]=0`). The fresh test loan already contained
zero. Reusing a loan with an old nonzero offset made the fault visible.
