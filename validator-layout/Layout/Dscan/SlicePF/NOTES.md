# Slice PF

[observed] Lane `sc-lay-PF`, working alone in the assigned Studio B worktree.
Start clock: **2026-11-01 17:01:36 UTC**. Deadline: **20:01 UTC**.

## Governing context

[observed] Read `SPLIT.md` in full, then frozen `Checker`, `Relation`,
`Slices`, and `Assembly`, before proof construction. Applied the local
`llp-orient` and `style` skills. Foundation is empty; root/current LLPs are
Draft. Scope is the frozen `AccessSlice true`, with new files only here.

[observed] Governing references are LLP 0002.003 §3.1 (the canonical theorem
and trusted base), §3.3 (same execution for safety/completion), and
LLP 0002.003.001 §7.14 (the existing proved dscan image). No design or frozen
statement change is needed. Hand-off from orientation: none.

## Construction

[observed] `Static.lean` defines a 25,904-byte `FrameSpec` with the exact
`SPromote.Context.links`, and checks its slot bounds and separation.
`Checks00`–`Checks09` kernel-check 70 chunks, covering all 4,423 prefix words
of image 4 through `SDscan.WordTransport.wordAt`. Undecodable holes impose
no instruction premise. Each decoded word has semantic GP framing, does
not write x6, cannot produce a pool tag in x6, and has the required direct
frame operand bounds and slot separation. Evaluation first found no failing
sites; the chunk theorems supply the kernel evidence.

[observed] `Tags.lean` proves that the supplied deterministic classifier's
actual environment update preserves x6's data tag. It does not require a
fixed environment at joins. `Prefix.lean` connects the finite checks to a
decoded instruction on an arbitrary supplied old prefix using old fetch
validity and safety-preserved image placement. Its induction retains both
the actual x6 frame base and that history environment's x6 data tag.

[observed] `Placement.lean` derives `FramePlacement` from the pairing and
both admitted contracts. The kept domain is exactly `KeptByte`; ordinary
accesses avoid every byte of saved links. The same frame is disjoint from
both pool placements, even when old/new image bases differ.

[observed] `Access.lean` exports `direct_access`, converting these facts into
the frozen `AccessAt`; `Proof.lean` applies it to the supplied prefix:
ordinary reads use `FramePlacement.load_guard`, ordinary stores use
`store_guard`, and LR saves/restores use `slot_member`. Actual old
`DataSafe` plus `ready_of_allowed` supplies every initialized restore byte;
no initial saved bytes are assumed ready.

## Validation status

[observed] The exact theorem is closed with no extra hypotheses:

```lean
Layout.Dscan.SlicePF.proof : Layout.Dscan.AccessSlice true
```

[observed] Its printed axioms are exactly `propext`, `Classical.choice`, and
`Quot.sound`. The clean serial build removed only this slice's `.olean`
outputs and compiled **17/17 modules in 115.54 seconds**, with zero errors or
warnings and **3.72 GB** maximum reported process RSS. The final axiom report
is in `raw/PF-final-Proof.log`. All 70 chunk theorems were rebuilt in this pass.
The four frozen source SHA-256 values match `SPLIT.md`; no existing source
file changed. Source scans found no proof admissions, custom axioms,
`native_decide`, or `bv_decide` in the delivered files.

[observed] Every Lean command runs inside `validator-layout/`, under the required
guard with `LAKE_JOBS=1 LEAN_NUM_THREADS=1`, `-M 30000 -j 1`, and offline Lake.
Logs are `raw/PF-*.log`. No agents, network, remote commands, stash, commits,
or repository gate were used.

## Reuse and files

[observed] Reusable exported adapters are `instruction_checked` (a decoded
chunk word has the checked forms), `current_check` (the same fact on an
actual old prefix), `prefix_frame` (actual frame base and history data tag),
`placement` (both pool placements), and `direct_access` (the complete local
frame-access guard). They require no other lane's proof.

[observed] Delivered Lean files: `Static.lean`, `Checks00.lean` through
`Checks09.lean`, `StaticFacts.lean`, `Tags.lean`, `Placement.lean`,
`Prefix.lean`, `Access.lean`, and `Proof.lean`. This note is the eighteenth
new file. Every file is below 1,500 lines.

[observed] Finish clock: **2026-11-01 17:16:49 UTC**. Total elapsed: **15 min 13 s** (913 seconds), including orientation, proof development, clean rebuild, and handoff notes. No open goals remain. No commit was made.
