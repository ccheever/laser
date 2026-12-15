# Location audit response

The audited K implementation returned the same answers as Rust whenever
the caller supplied enough memory. The changes cover missing cases, remove
host assumptions and handle short workspace loans in the replay drivers.
The K implementation and the original Rust tests remain unchanged.

## F1. Running from a different checkout

`check.sh` locates the crate relative to the script. It takes the tools,
Rust workspace, build directories and optional SDK selection from the
environment. Cargo's artifact messages identify the release libraries.
The adapter copies the Rust tree with Python and compares the original
test and dependent sources with the overlay before running them.

I launched the full check from outside the checkout with a fresh Cargo
target, `RUST_TREE` set and the lane variables unset. Separately I ran
`bash check.sh build` from a copy containing only the manifest, K files,
build scripts and C driver. No Rust source, generator or lane environment
was present in the copy. The joined K source was byte-identical to the
full check's source.

## F2. Reproducing the evidence

The reference workspace runs `rustc --version` and records its actual
output in `evidence.json`. This run used Rust 1.100.1 on macOS arm64.
The full check passed in 8 minutes 12 seconds with a fresh Cargo
target and an existing Laser cache. The auditor stopped the earlier
Linux run during its URL pass. Linux runtime remains unmeasured.

The URL pass now needs 24 batches for 23,823 records. Up to eight calls
share a test function. Each call compares the complete Rust answer and
returns the offending record's one-based position on mismatch. Two batch
workers run alongside the mutation and adapter checks. The evidence
counts only IDs in completed, passing batches and removes overlap with
the 242 focused tests. As a negative control I changed only the sixth
answer in a scratch batch of eight. Pilot returned `Ok(6)`, both compiled
arms returned 6, and the test command failed with 0/1 passed.

The other 138,684 behavioral records have results only from native,
forced sanitizer and Wasm replay. They confer no additional Pilot
coverage.

## F3. Mutations and missing boundaries

`oracle/audit.rs` adds 1,187 behavioral vectors. Removing that block
reproduces the previous vector file byte for byte. `oracle/mutate.py`
seeds all 22 audit changes alongside the previous 32. Each must build
with Lean and produce a genuine answer mismatch in Wasm. A compiler
failure, trap or capacity report cannot satisfy this gate. All 54 were
refused, including the 11 missed by the prior checks.

| Audit mutations | Distinguishing checks |
|---|---|
| m01, m02 | Decode %F4%90%80%80 and %ED%A0%80, adjacent valid scalars and malformed prefixes |
| m03, m04 | Compare the first protocol byte in a:b against x and search /p?sort&sort=2 for sort |
| m05a, m25 | Map two captures to id and omit a required mapping |
| m05b | Resolve dot, double dot, escaped dots and decoded slashes under /old-note/:old |
| m12 | Compare an empty static page domain with a populated one for literal and capturing redirects |
| m14, m15 | Reject xn/:old, duplicate rules, renamed overlapping captures and intersecting literal rules in either order |
| m13 | Compare ordered query keys q, qq and qqq in both insertion orders |
| m08 | Open valid shallow trees with 63 and 64 destinations, then reject 65 |
| m22, m23, m24, m26, m27 | Exercise all 128 ASCII bytes in path, query, fragment and component encoding |
| m06a, m06b, m07, m09, m10 | Check DEL, CR, unsigned overflow, mixed-case encoded dots and mixed-case HTTP schemes |

The redirect corpus grew from 25 to 82 records. All 82 run under
`laser test`, including refusal reason, detail and fix or the successful
status and URL. Together with the mutation and integration checks this
supports rung 3 for redirect. There is no claim of independent reapproval.

## F4. Runtime ownership

The audit confirmed runtime dispatch for all eleven URL functions and
redirect construction, resolution and rewrite. The integrated suites
exercise the generated K library. The ordered callback probe also checks
the caller-supplied rewrite pattern. Rust retains ABI conversions,
diagnostic interning, caller callbacks, stack edits guided by K actions,
row borrowing, const policy conversions and derive glue. The README
identifies those boundaries. No other row claims rung 3.

## F5. Compiler hazards

The audit found no silent compiler defect. The joined K digest is unchanged.
A repeat source scan found 273 distinct declarations, no duplicate names
and only the seven expected compiler intrinsics outside that set. There
are no eq_at calls, floating-point types, i64 slices, arenas or pools.
The Wasm tests retain the explicit one-MiB stack.

## F6. Accounting

All ten trial files have kind test. Four include implemented K algorithms.
The other six remain Rust fixtures, assertions and reports. Production
coverage is nine files and 3,553 lines. All 22 ledger counts match
`wc -l` at the Rust pin, totaling 6,452. The assignment counted a final
empty line in each file, totaling 6,474.

## F7. Workspace exhaustion

I reproduced the original failures before changing the drivers. With
1,048,576 copies of x, native location_of reported mismatch 1. Wasm
reported mismatch 1 for both canonical and location_of. Separate ABI
probes now check both operations at 300,000 and 1,048,576 bytes against
Rust on native, forced ASan/UBSan and Wasm. Each driver must demonstrate
a capacity retry and match all four answers. Wasm rebinds its views
after memory growth. No trap or answer mismatch is retried.

The Rust test adapter checks request sizes and reservations, starts with
a bounded allocation and stops growth at the ABI's u32 limit. The K
workspace still costs one word per byte plus intermediate allocations.
The four large probes exceed Pilot's fixed workspace and are reported
separately. Near-gigabyte requests remain untested.
