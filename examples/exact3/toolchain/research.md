# Toolchain port study

## Thin slice

The first workload is successful unsigned device validation of the
56-byte Mach-O from payload_tests.rs. Each optimized binary runs 500,000
calls per sample with an opaque input and checks acceptance each time.
Record seven alternating Rust/K pairs, an extra Rust control per pair,
inner elapsed nanoseconds and per-process high-water RSS in bytes.
This measures the public payload call, including K's generated binding.
RSS includes startup. Treat all samples as a baseline only. The later
integrated workload is an ordinary bootstrap pack and verification.

The shared declarations are flat integer rows. Native imports avoid
duplicating these in each job. Private helper calls are joined in
payload/order. The host lends immutable bytes and a private output loan.
K checks command boundaries, platform and signature policy and writes
the exact first reason and remedy. Discard undersized output and retry.
The oracle reuses the pin's test input constructors in scratch. It calls
unmodified Rust for answers, and compares those answers with committed
vectors before replay. No dependency stand-ins in this slice.

[Initial samples](oracle/initial-bench.txt) on macOS arm64 gave a median
of 3,660,833 ns in K and 2,529,250 ns in Rust. Peak RSS was about 6 MB
for either arm. The binary links both implementations and the allocator
was not instrumented. The control varied and these data cannot establish
shipping parity. Initial 73 vectors agreed in all three arms and Wasm.
Six seeded edits changed an observed answer. Lean certified 66 of 95
sites in the native graph. The other 29 retain checks.

## Apple containers and Windows

The 288-vector replay passed three arms and Wasm with 393 of 662 native
graph sites approved. Six mutations cover the older thin-image slice only.
The newer parsers keep fixed stack state. They check every fat slice extent,
including foreign entries, and back PE entry points with executable section
data. A BSD member retains the enclosing file offset for diagnostics. The
native shared XtcSpan import works without a second declaration. Base 005
supplies integer parsing, UTF-8, whitespace and formatting. The API's
unchanged Unicode escape table is joined for debug printing. No platform
loader is called. DLL answers come through Rust's directory API.

## ELF

K checks ELF64 program headers, resolves dynamic tables through the first
covering load, then validates every needed string before runpaths. It
remembers a policy error while continuing to look for a higher priority
string error. A second header scan replaces a growable load vector.
Separating the two string passes also restored Lean certification after
a nested loop failed. The native graph approved 503 sites and retained
321. All 459 vectors passed the three arms and Wasm, including bad table
extents, conflicting policies and malformed strings. The integrated host
and extended mutations remain to be checked.
