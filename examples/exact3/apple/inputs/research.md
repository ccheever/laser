# Apple inputs study

## Deadline

The first differential uses the exact Deadline declaration and arm
function extracted into a scratch Rust unit. The harness harvests the
four explicit arm calls in tests.rs and adds suspension readings,
boundary values and a deterministic 32-sample sequence. The linked
comparison separately resolves exact-apple-inputs with Cargo. The K build
uses the unedited engine/api types and no Rust source.

The first seed run reported `4 seeded, 3 refused, 0 timed out, 1 SURVIVED`
for wait >= 0 changed to >. A new input (-0, -1, +0) then gave
`FAIL test_ai_deadline_11: pilot=Ok(0) arm1=...0 0 arm2=...0 0`,
49/50 passed. Rust's leeway was positive zero. The strict comparison
now selects positive zero for either sign of zero. The same edge is
covered for tolerance. Both optimized and debug reference copies agree.
Nonfinite readings exercise the unordered branch. NaN bit conversions
in K canonicalize payloads. Input NaN due times are outside this sample.

Lean checks the two stores. The caller loans two output words and
unpublished cells stay untouched on absence or short capacity. The
output pair, unlike the optional Rust value, needs a capacity check
at the ABI. There is no heap allocation in either deadline computation.

Nine alternating pairs of 500,000 calls each follow (Rust ns, K ns,
digest after the call count). Rust inlines the extracted function.
K includes the generated FFI boundary. The first benchmark's rotating
XOR cancelled to zero over a repeated cycle. This rerun uses a rolling
multiplicative hash. Neither shared-host scheduling nor a combined RSS
measurement isolates a speed or memory difference.

```
500000 4600333 92683417 17700575094605021184
500000 30949167 28385416 17700575094605021184
500000 4554833 73684459 17700575094605021184
500000 70483750 15795333 17700575094605021184
500000 72361375 60169500 17700575094605021184
500000 74384209 56668792 17700575094605021184
500000 40848291 36557375 17700575094605021184
500000 69051083 86760000 17700575094605021184
500000 71118541 106047791 17700575094605021184
             1949696  maximum resident set size
             1196392  peak memory footprint
```
