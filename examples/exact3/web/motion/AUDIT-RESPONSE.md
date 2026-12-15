# Web motion audit response

Both reviews examined the implementation ending at 31a5b3b65. This response
uses A numbers for AUDIT.md and M numbers for AUDIT-2.md. The original
evidence predates both the compiler update and these changes.

## F1 in both reports — shared math

The old join discarded the shared math and kept private routines. Before
changing the implementation I added oracle/math.lsrk and saw failure mask
7. The three wrong values were exp(-1e15) = 1, log(0) finite and pow(0,0)
= 0. The expected answers are positive zero, negative infinity and one.

The new join follows the current motion manifest, takes the shared math
from vendor/base/libm and excludes the private color kernels. The color
callbacks in transitions.lsrk call shared functions. The photo path
projects the web slots into motion_runtime_change_pair. Event timing and
input projection use the shared runtime too. The web module keeps storage,
serial checks, hold updates and event publication in K.

- The three-arm test checks the three previous errors and the sine at
  input bits 0x3fd7c24ea20edd40. The libm sine ends in 70a0. The earlier
  review measured 709f with Apple's system library.
- oracle/math.rs checks ten outputs over 100,289 inputs each against the
  locked libm 0.2.16 dependency. Numeric NaNs compare by class. Every
  other bit must match. Platform differences and maximum finite ULP
  distances are recorded separately for each function in evidence.json.
- oracle/numerics.py builds a scratch reference with just the gesture
  runtime sin_cos and arena tan calls routed to that dependency.
  oracle/rotation.rs compares the encoded events of the same two contacts
  for 2,000 moves at 0.37123456789 radians per step. The libm comparison
  is mandatory. The stock platform comparison is measured independently.
  The Linux run had no rotation differences. The earlier Apple result
  of 118 differing steps is specific to that review's platform and inputs.

## F2 in both reports — stale text

I refreshed the transitive base text and index before changing the port.
check.sh runs the shared snapshot checker on vendor/base and
vendor/motion/vendor/base. It also compares the index directly with the
latest snapshot. Both roots match 006. The index comes from 006 even
though the enclosing motion tree still carries an older index.

## F3 in both reports — missed mutations

The gate builds each source edit in oracle/audit.tsv separately. It
requires a runtime assertion from the comparison. A compile error or
timeout fails this check. These inputs also run in the unmutated K replay.

| Edit | Test and discriminating result |
|---|---|
| A1 | zz_audit_clock observes node 7 at 0.5. One representable step earlier fails with ClockWentBackwards. At equality begin_pair must return consecutive serials and the original pair. |
| A2, A3 | test_wm_preflight starts with 253 slots charged. A tap and a photo transform cost four. No ID or slot may be consumed, even before the outer rollback. |
| A7 | The private cursor starts one before the final u32 ID. The final allocation succeeds and the next fails without advancing the cursor. A separate probe exhausts the gesture IDs first. |
| M2 | zz_audit_exclusive requires ConflictingRelation and the exact message for opposite exclusive edges. |
| M4 | zz_audit_springs retargets Translate.w from 10 through 50 to 90. Its first retargeted frame must retain the fourth component. |
| M6 | The opacity test lowers at 0.5, observes again at 0.1 and lowers at 0.5. The clock stays at 0.5 and the new descriptor must appear. |
| M8 | The browser trace removes node 2^63 + 2048 while node 2^63 is playing. The first node's removal must leave 1,255 words of output. |

The reviewers already rejected A4 and M1 on Height handling, A6 on an
invalid hold, M3 on the recognizer limit and A5, M5 and M7 on photo
rotation. The traces and limit probes remain. The photo arithmetic now
lives in the shared runtime, so the former local rotation edits are no
longer source substitutions at those sites.

The supplementary kmutate run covers the 14 local implementation files.
The raw results are under oracle/kmutate. See mutation-survivors.tsv for
each equivalence argument. The extra private probes inspect missing
properties, active and stale rotation ownership, signed-zero clamps,
stillness, refusal precedence, malformed UTF-8, registration errors and
pan tracker reset and overflow. Compilation refusals and a stalled trim
on a malformed input with its guard removed are separate from the
semantic edits required by the gate.

## F4 in both reports — clean build and macOS

check.sh exports CARGO_PROFILE_RELEASE_LTO=false before invoking Cargo.
This prevents Apple's linker from having to read incompatible thin-LTO
bitcode. oracle/host.py selects the system linker for native Darwin
laser test arms by removing -fuse-ld=lld from the clang arguments.
It preserves sanitizer flags and Wasm linkage. I tested argument forwarding
with a recording driver. The clean archive run used Linux x86-64.
I had no macOS arm64 host to rerun either Apple linker or the sanitizer
arm there. The gate requires all three arms on both systems.

## F5 in both reports — pure Rust codec bypass

The control used to replace adapter bodies, so it could also break a
pure Rust implementation. oracle/integration.py now intercepts generated
native bindings just before the K calls. It runs the unmodified tests
with the session and codec disabled separately. It then disables each
of the eleven codec entry points individually against the expanded suite.
Every interception must fail a test. Finally it installs the original Rust
codec in a scratch copy. All tests must still pass in that copy with K
codec calls disabled. A Rust implementation in the primary adapter thus
fails the first control. The Wasm bypass still has to fail comparison
with Rust.
