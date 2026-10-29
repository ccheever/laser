import SClean.Split.Memory.Cleanup.RowStep

/-!
[inferred] Reification retains exactly demanded meanings. At block exit the
kernel-checked output comparison yields equality only on the block's demanded
data; dead private payloads receive no boundary equality obligation.
-- @ref LLP 0002.003#34-producers — carry live interpretation through finite tables and block output checks.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

namespace Cursor
variable {run : Run} {source target : FragmentV1Machine.State}

theorem targetOut (cursor : Cursor run source target) : cursor.targetRow.out = cursor.nextDemand := by
  have checked := (cursor.certificate.targetRow cursor.offset cursor.bound).2.2
  simp only [TargetDemand.rowCheck,Bool.and_eq_true,decide_eq_true_eq] at checked
  exact checked.1.1.1

theorem sourceOut_keys (cursor : Cursor run source target) : ∀ q ∈ cursor.row.out, q ∈ Tables.keys cursor.block := by
  have within : cursor.offset < cursor.block.afters.size := by
    rw [cursor.certificate.sizes.2.2.1]
    exact cursor.bound
  have present : cursor.row.out ∈ cursor.block.afters := by
    rw [cursor.certificate.sourceOut cursor.offset cursor.bound]
    simp only [Array.getElem?_eq_getElem within,Option.getD_some]
    exact Array.getElem_mem within
  exact TableDomain.after cursor.block cursor.row.out present

theorem targetOut_keys (cursor : Cursor run source target) : ∀ q ∈ cursor.targetRow.out, q ∈ Tables.keys cursor.block := by
  intro q member
  exact List.contains_iff_mem.mp (List.all_eq_true.mp (cursor.certificate.targetRow cursor.offset cursor.bound).2.1 q member)

theorem reify_after (cursor : Cursor run source target) (result : Symbolic.Pair) (after : Tables.State)
    (afterEq : after = Tables.reify (Tables.keys cursor.block) result)
    (meaning : Meaning run.a.frames (sourcePool run.base) (targetPool run.a) cursor.row.out cursor.targetRow.out result
      (Word.exec cursor.instruction source).machine (optionalState cursor.next target).machine) :
    Meaning run.a.frames (sourcePool run.base) (targetPool run.a) cursor.row.out cursor.targetRow.out (Tables.interpret after)
      (Word.exec cursor.instruction source).machine (optionalState cursor.next target).machine := by
  rw [afterEq]
  exact meaning_reify _ _ _ _ _ _ result _ _ meaning cursor.sourceOut_keys cursor.targetOut_keys
    (TableDomain.scalar cursor.block 33 (Or.inr (Or.inr rfl)))

theorem final_index (cursor : Cursor run source target) (last : cursor.offset+1 = cursor.block.source.size) :
    cursor.index = cursor.block.stop-1 := by
  have size := cursor.certificate.sizes.1
  have lower := cursor.certificate.flow.nonempty
  dsimp only [index]
  omega

theorem final_sourceOut (cursor : Cursor run source target) (last : cursor.offset+1 = cursor.block.source.size) :
    cursor.row.out = cursor.block.out := by
  have final := cursor.certificate.boundaries.2
  rw [←cursor.final_index last] at final
  exact final

theorem final_targetOut (cursor : Cursor run source target) (last : cursor.offset+1 = cursor.block.source.size) :
    cursor.targetRow.out = cursor.block.out := by
  rw [cursor.targetOut]
  simp only [nextDemand,show ¬cursor.offset+1 < cursor.block.source.size by omega,↓reduceIte]

theorem output_equal (cursor : Cursor run source target) (after : Tables.State)
    (last : cursor.offset+1 = cursor.block.source.size)
    (ran : tablePrefix cursor.block (cursor.offset+1) = some after)
    (meaning : Meaning run.a.frames (sourcePool run.base) (targetPool run.a) cursor.row.out cursor.targetRow.out (Tables.interpret after)
      (Word.exec cursor.instruction source).machine (optionalState cursor.next target).machine) :
    ∀ q ∈ cursor.block.out, view run.a.frames (Word.exec cursor.instruction source).machine q =
      view run.a.frames (optionalState cursor.next target).machine q := by
  have checked := prefix_output cursor.block after (by rw [←last]; exact ran) cursor.certificate.tables
  obtain ⟨environment,_bases,related⟩ := meaning
  have sourceOut := cursor.final_sourceOut last
  have targetOut := cursor.final_targetOut last
  have outputMeaning : TableFold.OutputMeaning cursor.block run.a.frames after
      (Word.exec cursor.instruction source) (optionalState cursor.next target) := by
    refine ⟨environment,?_,?_⟩
    · intro q member allowed
      exact related.1 q (Or.inl (sourceOut.symm ▸ member)) allowed
    · intro q member allowed
      exact related.2 q (Or.inl (targetOut.symm ▸ member)) allowed
  intro q member
  have noLR : q ≠ 30 := DataDemand.no_lr q
    (List.all_eq_true.mp (cursor.certificate.data cursor.offset cursor.bound).1 q (sourceOut.symm ▸ member))
  exact TableFold.output cursor.block run.a.frames after _ _ outputMeaning checked q member noLR (cursor.certificate.flow.out q member)

#print axioms reify_after
#print axioms output_equal
end Cursor
end SClean.Split.Memory.Cleanup
