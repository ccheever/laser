import SDscan.Split.InlineIdent.Replay.Helper.Incoming
import SDscan.Split.InlineIdent.Replay.Continue
import SDscan.Split.InlineIdent.Replay.Map.Facts

/-! [inferred] Rejoin the actual original execution after a local inline scan.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — the continuation's context comes from its actual remaining source prefix.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem helper_pair_continuation (old : SShape.Run) (head tail : List Instr) (instruction : Instr)
    (split : old.shaped = head++instruction::tail) (target : FragmentV1Machine.State) (start limit : Nat)
    (pair : ScalarHelper.HelperPair old.a old.a.imageBase (Word.execute head old.target) target start limit (instruction::tail)) :
    OriginReplayBoundary old 4421 (Word.execute (pair.sourcePath.indices.map ScalarHelper.scalarGet) (Word.execute head old.target)) := by
  let prefixCode := head++pair.sourcePath.indices.map ScalarHelper.scalarGet
  have sourceSplit : old.shaped = prefixCode++pair.tail := by
    exact split.trans ((congrArg (fun remaining => head++remaining) pair.sourceSplit).trans (List.append_assoc .. |>.symm))
  have pc : (Word.execute prefixCode old.target).machine.pc = old.a.imageBase+BitVec.ofNat 64 (4*1889) := by
    rw [Word.execute_append]
    exact pair.sourcePath.pc
  have nonempty := shaped_suffix_nonempty old prefixCode pair.tail sourceSplit 1889 (by decide) pc
  cases suffix : pair.tail with
  | nil => exact False.elim (nonempty suffix)
  | cons next rest =>
    rw [suffix] at sourceSplit
    obtain ⟨number,facts,bound,atNode,holds,position,contextBound⟩ := origin_actual_prefix old prefixCode rest next sourceSplit
    have index := origin_prefix_index old number bound facts atNode _ position 1889 (by decide) pc
    have unique := (origin_macro_unique number bound).2.1 index
    have mapped : originReplay number = some 4421 := by rw [unique]; decide +kernel
    have result : OriginReplayBoundary old 4421 (Word.execute prefixCode old.target) :=
      ⟨number,facts,bound,atNode,holds,mapped,position,contextBound⟩
    simpa only [prefixCode,Word.execute_append] using result

#print axioms helper_pair_continuation
end SDscan.Split.InlineIdent
