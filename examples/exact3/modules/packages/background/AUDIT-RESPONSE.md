# Background package audit response

The independent audit lowered lib.rs to rung 2 and native.rs to partial
at rung 1. The results below are local checks for the next review.

## F1. Debug escaping

[Regression vectors](oracle/vectors.rs) went in first at 9d1be7457.
The original K passed 6 of the 15 added cases. Tests 155 through 161,
165 and 166 failed on optimized native, ASan/UBSan and Pilot. The seven
reported inputs were NUL, backspace, vertical tab, form feed, DEL, U+0085
and U+200B. Combining characters and a joiner also differed.

[bg_debug](door.lsrk) decodes compact JSON string tokens, emits Rust short
escapes or lowercase hexadecimal escapes and quotes the result for the
outer JSON string. Both Custom fields use the same path. A committed
[table](debug_table.lsrk) holds 24-bit transition points between literal
and Unicode escape runs. The full check rebuilds the table with the pinned
[Rust generator](oracle/debug_table.rs) and checks it byte for byte.
The K-only build reads it directly.

[The differential example](oracle/generated.rs) passes each of the
1,112,064 valid Unicode scalars to bg_settled_reply in both a single-scalar
code and a message with surrounding letters. It compares output bytes
with Rust's Debug for the original DoorError. No result depends on the
external door retaining the error string.

## F2. Host boundaries

With only an api.example HTTPS grant on port 443, vectors 167 and 168
deny bpi.example and api.examplf. Vector 169 grants api.example.
[Seeds](oracle/mutations.py) 130 and 131 skip the first and last bytes
respectively. The generated URL chains also vary scheme, authority,
port, delimiters and hop order.

## F3. Invalid path bytes

[The private test](oracle/private.lsrk) test_bg_invalid_tail uses the
same grant and the same valid prefix with a final x or byte FF. Only
the second URL returns tag 1. Seed 132 drops UTF-8 validation. The
release generator checks all 256 single-byte tails against Rust UTF-8
validity. A Rust string cannot carry an ill-formed tail.

## F4. Admission arguments

The [Rust mirror](oracle/doors.rs) records the full admission request
using the package and flags it supplies to the live admission API.
[Native and Pilot replay](oracle/host.py) and [Wasm replay](oracle/wasm.js)
compare the entire serialized request before returning the completion.
This includes the original call, package, user activation, foreground
and owner-sync flags. Seeds 133 through 136 change each flag and the
package separately.

## F5. Tool identity

[The driver](oracle/run.py) takes K_PIN, then LASER_PIN, then the Git
revision containing the resolved compiler. The compiler binary and
checker have independent SHA-256 entries. A scratch test with an
intentionally different compiler-pin file still selected K_PIN.
Rust identity comes from EXACT3_PIN or the reference checkout and
the actual rustc version.

## Scope

The adapter projects typed Rust values across the ABI, supplies buffers
and performs K's requests on the caller's ModuleDoor. K owns the
package logic, including grant parsing, reducer updates and settlement.
The check also forces an early return from each exported K body in a
separate instrumented adapter run. A successful unchanged replay in
any of these runs fails the check.

The two ignored Swift probes and the macOS-only typecheck in tests.rs
remain unverified on Linux. They require macOS and Xcode.
