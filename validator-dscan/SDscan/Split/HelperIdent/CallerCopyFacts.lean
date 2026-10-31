import SDscan.Split.HelperIdent.GateMeta

/-! [observed] Literal finite caller copy interfaces. [inferred] Their values
are interpreted by the generic checked copy semantics, not by trusting data.
-- @ref LLP 0002.003#34-producers — keep the four caller save/reload regions separate.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 2000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

def callerBlocks := [callerAtCopies,callerAtReloads,callerHelperCopies,callerAfter]

theorem caller_blocks_checked : ∀ ops ∈ callerBlocks,
    (∀ op ∈ ops, op.baseSafe) ∧
    (ops.map Copy.instruction).all (SClean.RegisterPath.keeps 6) = true ∧
    copyPullback ops = true ∧ Recipe.linear (ops.map Copy.instruction) = true := by decide +kernel

theorem copy_word (a : EntryInput) (s : FragmentV1Machine.State) (operations : List (Copy 3238))
    (base : s.machine.x 6 = a.frames) (nowrap : a.frames.toNat+25904 ≤ 2^64)
    (baseSafe : ∀ op ∈ operations, op.baseSafe) (q : Nat) :
    SPromote.WordView.view 3238 a.frames (Word.execute (operations.map Copy.instruction) s).machine q =
      SPromote.WordView.view 3238 a.frames s.machine (SPromote.Transfer.origins (operations.map Copy.pair) q) := by
  rw [Word.execute_machine,execute_view a.frames 3238 s.machine operations base nowrap baseSafe,SPromote.Transfer.execute_origin]

 theorem caller_common_loads : ∀ ops ∈ [callerAtCopies,callerHelperCopies], ∀ offset ∈ copyLoads ops,
    offset ∈ [11048,11056] := by decide +kernel

 theorem caller_common_bounds : ∀ offset ∈ copyStores callerAtCopies++copyStores callerHelperCopies++[11048,11056],
    offset%8 = 0 ∧ offset+8 ≤ 25904 := by decide +kernel

 theorem caller_reload_origins : ∀ q ∈ callerRoots,
    SPromote.Transfer.origins (callerAtReloads.map Copy.pair) q ∈
      [6,29,108976,108984,108992,109000,109008,109016,109024,109032,109040,109048,109056,109064,109072,109080,109088,110768,110784] := by decide +kernel

 theorem caller_at_needs : ∀ q ∈ copyNeeds callerAtCopies [6,29,102224,102272,102280],
    q ∈ callerRoots++[3,4,111048,111056] := by decide +kernel

 theorem caller_helper_needs : ∀ q ∈ copyNeeds callerHelperCopies [6,29,108384,108392,108424,108432],
    q ∈ callerRoots++[3,4,111048,111056] := by decide +kernel

#print axioms caller_blocks_checked
end SDscan.Split.HelperIdent.Contextual
