# Clock integration

Use join.txt after the frozen schema and the same base and num providers
as oracle/replay.py. The standalone join uses base 007
text, fields, number, integral and remainder plus num records, writer
and date. All six base files including the libm license match snapshot
007 byte for byte under the existing 006 paths.

## For the lead

The live integration uses the session's live_owner and install_snapshot.
Please keep cp_clocks_context_chunk and cp_clocks_stage_stream in the
exports alongside cp_live_times_stage_context and cp_clocks_format_status.
Export cp_clocks_equal and cp_clocks_paged as well. The public context
still needs the Rust Clone and Debug surface. K compares fields for
PartialEq separately from the display key. A typed Turn loan must enumerate
TimeWrite entries, return is_live for an id and apply ordered text and
visibility and reservation changes with CoreFault replies. A Names loan must report role
presence and apply show and hide effects in the same sequence.
The current handles do not expose those operations to the K owner.

CpLiveImage stores one contiguous key. Call clocks/oracle/pages.py
install_pages(root) immediately after install_snapshot(root) to retain
keys beyond a single loan in the combined overlay. It adds a vector of
immutable K handles for strings totaling at least 65,536 bytes. Each
page stores at most 65,536 bytes after its empty locale delimiter. This
keeps the previous key distinct from the public context replaced by
set_host_facts before settlement. K retains at most 704 bytes of old
suffix for the slash-prefix test. A native paged key handle in CpLiveImage
would remove the extra host handle list. The generated owner limits
each individual loan to i32::MAX. The turn still controls acceptance.

The timer overlay now uses CpTimerStore, CpTimerEdit and CpTimerWords.
It calls site 4 of cp_run_resolve through cp_session_run and uses
cp_session_image and cp_session_image_candidate for values and reads.
Please include cp_clocks_boot_message in the session exports. The direct
lookup in this standalone overlay is for unsorted pending pairs. The
full session can keep its existing action owner for that lookup.

To relinquish the gate and key program vectors, the timer consumer
needs a typed step-table handle from lower, evaluation against an
Image loan including questions, and a tagged return with a Value or
Trap payload. The shared CpStepSpan stores numeric instructions.
core-eval Step also holds a linked native Frame callback. Passing a K
function as a parameter cannot invoke this Rust pointer or borrow its
Frame. K spells MissingRouter, the two local key errors and Trap
wrapping. Other cases still need a nested Trap provider. The current dispatcher yields
a callback loan. It carries neither the program nor diagnostic data.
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
Clone, Debug, external calls and nested diagnostic detail described in coverage.csv. K owns
display change detection and all slot ordering. The parent should use
these group rows once, with the original physical lengths 558 and 515.
