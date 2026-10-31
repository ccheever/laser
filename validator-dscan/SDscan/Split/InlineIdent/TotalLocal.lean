import SDscan.Split.InlineIdent.Local

/-! [inferred] Include the scalar and vector inactive guards, even for reversed bounds.
The effective least-boundary interval ends at `max start limit`; an inactive
hardware guard returns `start` and performs no descriptor or source load.
-- @ref LLP 0002.003#34-producers — totalize the local scan without strengthening its incoming order.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem inline_pair_total (old : SShape.Run) (head tail : List Instr) (instruction : Instr)
    (split : old.shaped = head++instruction::tail)
    (sourcePC : (Word.execute head old.target).machine.pc = old.a.imageBase+13440)
    (target : FragmentV1Machine.State) (targetPC : target.machine.pc = old.a.imageBase+13440)
    (cursor : target.machine.x 5 = (Word.execute head old.target).machine.x 5)
    (limit : target.machine.x 7 = (Word.execute head old.target).machine.x 7)
    (descriptor : target.machine.mem.readLE (target.machine.x 6+0x47c8) 8 = old.a.source)
    (home : (Word.execute head old.target).machine.x 5 < (Word.execute head old.target).machine.x 7 →
      AccessAllowed target ⟨true,target.machine.x 6+0x47c8,8⟩)
    (readable : SourceReadable old.a target)
    (bytes : ∀ offset, offset < old.a.n+64 → target.machine.mem (old.a.source+BitVec.ofNat 64 offset) =
      (Word.execute head old.target).machine.mem (old.a.source+BitVec.ofNat 64 offset))
    (padding : ∀ i, i < 64 → ScanSpec.byteAt target.machine.mem old.a.source (old.a.n+i) = 10) :
    Nonempty (InlinePair old.a old.a.imageBase (Word.execute head old.target) target
      ((Word.execute head old.target).machine.x 5).toNat
      (max ((Word.execute head old.target).machine.x 5).toNat ((Word.execute head old.target).machine.x 7).toNat)
      (instruction::tail)) := by
  let source := Word.execute head old.target
  let start := (source.machine.x 5).toNat
  let bound := (source.machine.x 7).toNat
  by_cases active : source.machine.x 5 < source.machine.x 7
  · have ordered : start ≤ bound := Nat.le_of_lt active
    have maximum : max start bound = bound := Nat.max_eq_right ordered
    rw [maximum]
    exact inline_pair old head tail instruction split sourcePC target targetPC cursor limit ordered
      descriptor (home active) readable bytes padding
  · have inactive : source.machine.x 7 ≤ source.machine.x 5 := Nat.le_of_not_gt active
    have targetInactive : target.machine.x 7 ≤ target.machine.x 5 := by rw [cursor,limit]; exact inactive
    have maximum : max start bound = start := Nat.max_eq_left inactive
    have startWord : source.machine.x 5 = BitVec.ofNat 64 start := by
      simp only [start,BitVec.ofNat_toNat,BitVec.setWidth_eq]
    let scalar : ScalarLoopWitness old.a.imageBase source start := {
      indices := scalarInactiveIndices
      checked := scalar_inactive_checked
      follows := scalar_inactive_follows old.a.imageBase source sourcePC
      cursor := (scalar_inactive_gp source 5).trans startWord
      pc := scalar_inactive_continuation old.a.imageBase source sourcePC inactive
      gp := fun r _ => scalar_inactive_gp source r }
    let neon : ScanWitness old.a old.a.imageBase target start (max start bound) := {
      result := start
      least := by rw [maximum]; exact ⟨Nat.le_refl _,Nat.le_refl _,by intros; omega,by omega⟩
      indices := doneIndices
      bounds := done_bounds
      follows := done_follows old.a.imageBase target targetPC targetInactive
      safe := done_safe target
      cursor := (done_gp target 5).trans (cursor.trans startWord)
      pc := by
        change (Word.execute doneCode target).machine.pc = _
        rw [done_pc target targetInactive,targetPC]
        bv_omega
      gp := fun r _ _ _ _ _ => done_gp target r }
    obtain ⟨remaining,sourceSplit,sourceSafe⟩ := scalar_actual_segment old head (instruction::tail) split
      scalar.indices scalar.checked scalar.follows
    exact ⟨⟨start,scalar,neon,rfl,remaining,sourceSplit,sourceSafe⟩⟩

#print axioms inline_pair_total
end SDscan.Split.InlineIdent
