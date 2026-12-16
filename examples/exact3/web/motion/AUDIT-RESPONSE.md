# Web motion audit response

## Latest review of a29b299aa0

The independent review confirmed all four rows at rung 3 and identified
eight gaps. The current build uses the pin from the environment, 3214567e,
also merged in e8e8008207. The coordinator retains the independent verdict.

### F1 — check stopped at the base index

I reproduced the index mismatch at byte 19. The nested index now comes
from snapshot 007. The shared motion manifest, timeline implementation
and newly listed row module are current. The two base refresh checks
and the index comparison run unmodified in check.sh. All thirteen libm
files and the nested text file match 007. The comparison still requires
the newest snapshot.

### F2, F3, F5 and F7 — four missed guards

oracle/programs.rs runs each witness through Rust and the adapter.
The harvested rows in oracle/trace.txt also run through native K, the
three test arms and Wasm. oracle/audit.tsv adds all four exact sites to
the separate mutation builds.

| Finding | Both sides of the guard | Failure with the edit |
|---|---|---|
| F2 MA | zz_pair_finite checks NaN and both infinities in every component and accepts the largest finite scale and a normal scale. | The shortened loop accepts a NaN scale. |
| F3 MC | zz_manual_and_gesture_serials probes the pan serial immediately after a known manual serial. The manual token remains accessible. The pan token must stay private for held, live, track, measured, update and end. | Dropping the owner check exposes the pan in held. |
| F5 MD | zz_photo_clamp moves two contacts at 5,000, 9,999, 10,000, 10,001, 20,000 and −20,000 px/s. Release uses the final move positions. The replay compares both components and the commit event. | Raising the cap passes through a speed greater than 10,000. |
| F7 MG | zz_velocity_w_cache lowers twice without a change, retargets away and back at the same clock with only the fourth velocity changed from 5 to 6, then lowers twice again. The new spring has 2,011 words. The repeated lower is empty. | Ignoring velocity.w suppresses the new spring. |

MB, ME and MF were already refused by the original release, tracking
and cancellation tests. The audit's 5,000 px/s description omitted the
coordinates on pointer up. Extending the same motion through release
gave 6,773.814… in Rust here. Holding the last positions gave 5,000.
The additional speeds cross the actual limit directly. The first
platform capture also exposed a difference from libm in a rotation
during the fast gesture. Both reference builds now run the full session
trace. Only the libm-routed trace supplies expected numeric bits.
The other comparison reports differences in rung2.platform_trace.

### F4 — node scaling

K appends dense node payloads and indexes them with a binary radix tree.
Each branch tests one differing bit, so a lookup traverses at most 64
branches. Branches borrow four header words from each of the first n−1
nodes. Removal compacts a branch and a payload independently. An ordered
tree walk preserves frame order. A session with no running curves skips
the full clock scan.

An ordinary node uses 736 words, down from 2,016. A node using linear()
stops claims two more 736-word pages so a replacement declaration cannot
damage the running curve. Page links survive node moves. Removing the
node frees those pages. Nodes with such curves can cost more than before.
Inserting a node can still move the active program and gesture arena
suffix. Clock changes with running curves still visit every node.

oracle/scale.rs and oracle/scale.py compare unsorted insertions at 1,000,
4,000 and 16,000 nodes, then reobserve and lower. The same test also
checks visibility through removal and reuse, interpolated values after
page moves and frame ordering across all 64 split positions. The clean
gate requires equal results. The benchmark records raw times and memory
in scale.json. See research.md for measurements.

### F6 — adapter methods answering in Rust

The control now records each completed operation inside the generated
native binding after a successful K status. Requests for more space do
not count. oracle/methods.rs clears the log around each separate public
call and requires exactly its expected operation. This covers the 32
methods in the reference plus Default, including wrappers sharing a
dispatch number. The harness checks the names against the reference
and records the mapping in rung3.method_operations.

In scratch the gate substitutes the original Rust pan_sample and
pan_release bodies and tracker. All ordinary tests must still pass.
The method check must then fail specifically for pan_sample. This is
in addition to the session, per-codec, pure Rust codec and Wasm controls.

### F8 — loaded hosts

The Wasm behavior runner allows ten minutes per process and retries a
timeout once in a fresh process. Both a timeout on retry and any
non-assertion failure fail the gate. The ABI bridge and named audit
replay have five-minute limits. The supplemental copy runner retains
a shorter limit to catch nonterminating edits.

### Supplementary mutation checks

The first sample after changing the node layout missed two edits in
wm_tick and one in wm_publish. test_wm_audit_state now distinguishes
a new fallback, an incomplete sample and the final sample by both the
return value and the stored state. Both files refused all six edits
each on rerun.

Seven dispatcher edits initially survived. test_wm_capacity now checks
the exact sizes for an existing and a missing node, an empty timer
batch and a state prefix ending at the last node with an existing
arena. wm_relation_overflow isolates the final representable product
so tests cover 858,993,458 through 858,993,460 relations without a
multi-gigabyte allocation. I separately reseeded each of the seven
edits in scratch and got nonzero capacity results 9, 11, 12 or 13.
The other >= on the same batch guard already failed with BoundsTrap
in test_buffers when changed to >.

## Earlier reviews of 31a5b3b65

Both reviews examined the implementation ending at 31a5b3b65. This response
uses A and M numbers from those earlier reports. The original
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
latest snapshot. Both roots matched 006 at that time. The latest refresh is documented above.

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
