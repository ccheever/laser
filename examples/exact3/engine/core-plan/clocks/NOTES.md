# Clock integration

Use join.txt after the frozen schema and the same base and num providers
as oracle/replay.py. The standalone join uses base 007
text, fields, number, integral and remainder plus num records, writer
and date. All six base files including the libm license match snapshot
007 byte for byte under the existing 006 paths.

## For the lead

The two adapter templates retain the session installer's replacement
points and the original clock_abi import. In the combined graph
expose cp_clocks_paged with the existing clock exports. The local
bindings/live.lsrk handles only the standalone ABI. Keep the shared
presentation functions and cp_timer_boot_error in the session ABI.

The standalone clock build now imports CpTimeContext and the context
and presentation functions from the lead. It uses install_snapshot
with session_abi enabled, followed by install_session_pages. One
CpLiveStore bank owns the compact head and all continuation pages.
Ops 5 and 7 seal the pages and head, and op 6 lends a page. A page
can end within a UTF-8 scalar. The older local pages installer is gone.

The compact comparison calls cp_context_open on both keys and
cp_context_changed on their independent splits. For large fields we
lend the locale and zone separately to cp_session_time_stage in
65,536-byte pieces. The current session live_bridge.rs sends each
whole string through a single u32 slice. Use this same chunking in
the combined PartialEq path to support fields exceeding u32::MAX.

CpTimeContext holds number bits and offsets. It lacks an owning public
string representation and the Clone and Debug operations required by
the exposed Rust carrier. The presentation cursor now checks both
providers, slot generation, spans and failures. Actual Turn and Names
loans still need core to enumerate typed writes, return liveness,
apply text, reservation and presence changes, query roles and change
visibility. The host also applies the crate's overflow policy.

The timer overlay now uses CpTimerStore, CpTimerEdit and CpTimerWords.
It calls site 4 of cp_run_resolve through cp_session_run and uses
cp_session_image and cp_session_image_candidate for values and reads.
The group imports cp_timer_boot_error with the lead's evaluator()
blocks. The installed adapter uses the same timer_wire.rs and
install_table with session_abi enabled. It never uses Rust Debug to
spell a diagnostic. In the combined installer, cap doubling at
u32::MAX before the final retry as the standalone group now does.
A message beyond the binding limit would need a paged writer. The direct
lookup in this standalone overlay is for unsorted pending pairs. The
full session can keep its existing action owner for that lookup.

To relinquish the gate and key program vectors, the timer consumer
needs a typed step-table handle from lower, evaluation against an
Image loan including questions, and a tagged return with a Value or
Trap payload. The shared CpStepSpan stores numeric instructions.
core-eval Step also holds a linked native Frame callback. Passing a K
function as a parameter cannot invoke this Rust pointer or borrow its
Frame. The current dispatcher supplies a callback loan. The new
timer wire and core-eval writer cover the full nested diagnostic.
The external Scope trait still requires a mutable BTreeSet read loan.
The timer projection exposes armed and next_ms to Rust hooks. The
standalone Rust session still invokes actions and lends change_key.

### Timer requests

Timer flags in bits 0 through 4 are frame, once, change, gated and keyed.
The seven u64 words of a slot are armed, key kind, key bits, next bits,
frame origin bits, frame k and rearmed. String bytes live beside the
slot. Gate and key code handles stay with the plan. Call cp_clocks_batch
for boot and gate passes. It returns 0 for an empty batch, 1 to proceed
and 6 for MissingRouter. cp_clocks_requests gives the lowering mask.

Start cp_clocks_eval at phase 0. Commands 1 and 2 request the gate and
key program. Resume with that phase, the gate tag and payload and any
failure. Command 4 skips the slot. Command 5 propagates the trap and
discards pending updates. Command 3 in the low byte runs cp_gate_step
with bit 8 as its gate input. Status 4 means unchanged, 2 and 3 indicate
NonFiniteKey and Return type mismatch. Publish with cp_clocks_apply.
Keep the five-word cp_clocks_invoke frame through the action. Its last
two words project change_key presence and bits on both entry and return.
Call it on success and refusal. Finish with the advanced slot and old key.

### Live presentation

Begin with rows=[0] and an empty byte store. Pass the write count to
cp_clocks_layout for the three required loan lengths. cp_live_times_begin
copies the retained prefix. Supply writes in turn order via
cp_live_times_observe with the result of is_live. Retired generations
cannot consume new storage, even if a turn has millions of writes.
The largest request is the retained prefix plus 65,536 new slots.
Start a zeroed three-word cp_clocks_prune cursor and answer each status 1 with is_live
for the slot in word 2. Call cp_live_times_stage_context with the old and new four-word
metadata and exact locale/zone byte slices from cp_time_context.
Use checked=true to detect arithmetic faults. The wrapped candidate
is complete on status 3 (day addition) or 4 (signed negation). Apply
the first fault with host_overflow before consuming any effects.
The Rust operation follows overflow-checks independently
of debug assertions. The low-level cp_live_times_stage
still takes an explicit reset flag for release calls without context keys.
Read has_text only on published snapshots. The write index occupies
offsets 48 through 63 of each 320-byte slot until publication. Display
bytes occupy the first 48 bytes and reservation bytes start at 64.

Use a separate zeroed five-word cp_clocks_advance cursor. Commands 1
through 8 are core and name effects in oracle/adapter/live_time.rs.
Word 2 is the slot id. Words 3 and 4 delimit the byte loan for a write.
Command 9 asks whether the id has a role. Resume with failure on a
refused effect. Status 10 aborts the candidate. Status 0 or 11 completes
the stage with unchanged or changed presentation. Ask cp_clocks_layout
for the retained lengths with zero additional writes.

### Census

The unmodified reference and overlay both enumerate frame and
web-fixture/routes/appearance beyond the stored list. Keep rung 3 open
until the upstream census passes.

### Coverage after adoption

Both group rows remain partial at rung 2. Rust still provides the
public string ownership, Clone, Debug and typed external calls in coverage.csv. K owns
display change detection and all slot ordering. The parent should use
these group rows once, with the original physical lengths 558 and 515.
