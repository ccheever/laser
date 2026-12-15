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

## Retaining an archive after a write failure

The original recursive classifier is compiled verbatim with observable
Foundation keys, object downcasts, domains, codes and iterators. The
276 traces cover the six failure shapes from the archive suite, single
and list children in the same frame, malformed entries, the inclusive
512 through 767 range, signed extreme codes, omitted keys and depths
through ten. Replay checks each requested operation and depth before
supplying its result. K holds a bounded stack of resume operations and
decides when a missing payload is safe to discard. The host retains
Foundation objects and their enumerators until K releases the frame.

The archive bypass returns false before traversing the root. The
unmodified ambiguous-write test then fails on the final genuine refusal.
With K in place the Metal and painter suites passed 247 and 60 cases.

## Presentation

The 28 traces observe the registration target and error callback, invoke
the original fallback block against eight statuses and compare dictionary
reads and console flags for every session shape. A missing key and a
non-Boolean object both refuse. A missing session does no key lookup.
The first double for the callback was an Rc alias, which caused Rust
E0308, `expected &Rc<dyn Fn(...)>, found &Rc<{closure...}>`. The revised
double erases the closure type on construction as the SDK does. All 43
mutations of the K decisions were refused. Host time uses the same
binary64 conversion as receipt callbacks.

The full cause traversal sweep rejected 183 of 184 mutations. The
[remaining branch](mutation-survivors.tsv) is redundant for a valid
request. The explicit request tags distinguish presence observations
from ordinary child enumeration. There were no timeouts.

## Native diagnostics and identity

The harness observes the original classifier's domain check and whether
it read an error code. Other inputs cover three layer identities under
a monitored swap, absent descriptions, Unicode and embedded zeros,
exceptions, sysctl failures, missing terminators, empty strings and the
128-byte build buffer. The build fixture substitutes the OS response at
the start of the original status check. Only K requests an error code
after matching the Metal domain. A diagnostic uses a size query and an
exact output loan. The host converts the resulting UTF-8 to String.

A smoke build initially failed in ffi.rs with Rust E0282,
`cannot infer type of the type parameter T declared on the function
null_mut`. The host now casts the expected raw pointer to an integer
using Rust's native width before passing a u64 token. The same six
smoke tests then passed. The final host sweep rejected 54 of 55 faults.
A length-one sysctl string always returns the invalid zero sentinel,
even if the early length check is removed for that case.

## Draw and descriptor selection

The original functions receive recording descriptors, pipeline objects
and draw encoders. The 270 cases include 133 direct requests, four
indirect binding choices, all 128 combinations of layer, sample and
usage values, and success and failure at each of four pipeline stages.
K computes the offsets and counts, including the case where no instance
will fetch indices, and the host emits a single SDK selector. The first
replay harness used a keyword as an argument and reported
`[LSR0002] expected parameter name; found fail`. Renaming it to fault
resolved this. All 81 seeded changes were refused without timeouts.

## Verification at the joined boundary

On compiler 2f0700f0 the 1,120 observations passed 99 tests on optimized
native, ASan plus UBSan, and Pilot with 24 targeted mutations rejected.
The unchanged Metal tests passed 247 with 5 ignored and painter passed
60 with 7 ignored. The separate pacing binary skipped its opt-in display
check. The texture creation, draw and clamp bypasses ran separately so
an earlier failure could not mask a later one. The nine native bypasses
include one per original ffi_faults test. The remaining six controls
belong to reports. The protocols are exercised on macOS arm64 only.

| K module | Seeded | Refused | Equivalent |
|---|---:|---:|---:|
| limits | 75 | 75 | 0 |
| encoding | 121 | 121 | 0 |
| errors | 184 | 183 | 1 |
| present | 43 | 43 | 0 |
| host | 55 | 54 | 1 |
| draw | 81 | 81 | 0 |
| Total | 559 | 557 | 2 |

[Raw outcomes](oracle/mutations.tsv) include every seeded change.
For a sweep start in this group and set GM_NATIVE_FOCUS as in the
README. Use a separate scratch target for each sweep. With the compiler
environment loaded the command is

```sh
kmutate "native_${GM_NATIVE_FOCUS}.lsrk" --root . --max 1000 --timeout 60 \
  --run './check.sh replay' --out "$CARGO_TARGET_DIR/native-faults.tsv"
```

The compiler's checked ABI takes only scalars and slices. Host memory
owns Objective-C references and the blocks, locks, main-thread markers
and native iterators needed to use them. The adapter still handles SDK
binding, object conversion, capabilities and thread handoff. The K
program does not issue SDK messages or compile a Metal kernel. A passing
check therefore supports a partial claim for each of the four production
files. It cannot qualify a device port in isolation.
