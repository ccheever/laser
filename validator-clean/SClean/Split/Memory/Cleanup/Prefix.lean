import SClean.TableStability
import SClean.Split.Memory.Cleanup.LoadModeTrace
import SClean.BorrowedReadTrace

/-!
[observed] Adapted local helper from the concurrent sc-s4p2b-values
worktree (2026-10-28). [inferred] Independently checked for the memory
induction; no other row theorem or row proof is imported.


[inferred] Prefix states below are prefixes of the authoritative table fold.
The helpers expose exactly the successful next row and final output check.
-- @ref LLP 0002.003#34-producers — tie local semantics to actual checked prefixes.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def tablePrefix (block : BlockData.Block) (offset : Nat) : Option Tables.State :=
  (block.source.zipIdx.toList.take offset).foldlM (TableFold.rowStep block)
    (Tables.reify (Tables.keys block) (Symbolic.initial block.live))

theorem array_split (instructions : Array Arm64.Instr) (offset : Nat) (bound : offset < instructions.size) :
    instructions.zipIdx.toList = instructions.zipIdx.toList.take offset ++
      (instructions[offset],offset)::instructions.zipIdx.toList.drop (offset+1) := by
  have within : offset < instructions.zipIdx.toList.length := by simpa only [Array.length_toList,Array.size_zipIdx] using bound
  calc
    instructions.zipIdx.toList = instructions.zipIdx.toList.take offset ++ instructions.zipIdx.toList.drop offset :=
      (List.take_append_drop offset instructions.zipIdx.toList).symm
    _ = _ := by
      rw [List.drop_eq_getElem_cons within]
      simp only [Array.getElem_toList,Array.getElem_zipIdx,Nat.zero_add]


theorem next_prefix (block : BlockData.Block) (offset : Nat) (bound : offset < block.source.size)
    (before : Tables.State) (ranPrefix : tablePrefix block offset = some before)
    (checked : Tables.check block = true) :
    ∃ after, TableFold.rowStep block before (block.source[offset],offset) = some after ∧
      tablePrefix block (offset+1) = some after := by
  obtain ⟨_shape,final,ran,_output⟩ := BlockShapeSound.values block checked
  have whole : block.source.zipIdx.toList.foldlM (TableFold.rowStep block)
      (Tables.reify (Tables.keys block) (Symbolic.initial block.live)) = some final := by
    rw [Array.foldlM_toList]
    exact ran
  rw [array_split block.source offset bound,List.foldlM_append] at whole
  change (tablePrefix block offset >>= _) = some final at whole
  rw [ranPrefix] at whole
  simp only [Bind.bind,Option.bind,List.foldlM_cons] at whole
  cases step : TableFold.rowStep block before (block.source[offset],offset) with
  | none => simp only [step,Bind.bind,Option.bind] at whole; contradiction
  | some after =>
    refine ⟨after,rfl,?_⟩
    unfold tablePrefix
    rw [List.take_succ_eq_append_getElem (by simpa only [Array.length_toList,Array.size_zipIdx] using bound),List.foldlM_append]
    simp only [Array.getElem_toList,Array.getElem_zipIdx,Nat.zero_add]
    change (tablePrefix block offset >>= _) = some after
    simp only [ranPrefix,Bind.bind,Option.bind,List.foldlM_cons,step,List.foldlM_nil,Pure.pure]

theorem prefix_stable (block : BlockData.Block) (offset : Nat) (before : Tables.State)
    (bound : offset ≤ block.source.size) (ranPrefix : tablePrefix block offset = some before) :
    StepStability.Pair (block.start+offset) (Tables.interpret before) := by
  induction offset generalizing before with
  | zero =>
    change some _ = some before at ranPrefix
    cases ranPrefix
    exact TableStability.initial block
  | succ offset ih =>
    have within : offset < block.source.size := by omega
    unfold tablePrefix at ranPrefix
    rw [List.take_succ_eq_append_getElem (by simpa only [Array.length_toList,Array.size_zipIdx] using within),List.foldlM_append] at ranPrefix
    simp only [Array.getElem_toList,Array.getElem_zipIdx,Nat.zero_add] at ranPrefix
    change (tablePrefix block offset >>= _) = some before at ranPrefix
    cases first : tablePrefix block offset with
    | none => simp only [first,Bind.bind,Option.bind] at ranPrefix; contradiction
    | some middle =>
      have step : TableFold.rowStep block middle (block.source[offset],offset) = some before := by
        simpa [first,List.foldlM_cons,List.foldlM_nil] using ranPrefix
      exact TableStability.row block _ offset middle before (ih middle (by omega) first) step

theorem prefix_output (block : BlockData.Block) (final : Tables.State)
    (ranPrefix : tablePrefix block block.source.size = some final) (checked : Tables.check block = true) :
    Symbolic.outputCheck block (Tables.interpret final) = true := by
  obtain ⟨_shape,actual,ran,output⟩ := BlockShapeSound.values block checked
  have same : Tables.execute block = some final := by
    unfold tablePrefix at ranPrefix
    rw [List.take_of_length_le (by simp only [Array.length_toList,Array.size_zipIdx]; omega)] at ranPrefix
    rw [Array.foldlM_toList] at ranPrefix
    exact ranPrefix
  cases Option.some.inj (ran.symm.trans same)
  exact output

#print axioms next_prefix
#print axioms prefix_stable
end SClean.Split.Memory.Cleanup
