import SDscan.Split.InlineIdent.Replay.Shadow

/-! [inferred] The unchanged scalar shadow also handles reversed incoming bounds.
-- @ref LLP 0002.003#34-producers — an inactive guard performs no source or descriptor read.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem scalar_shadow_pair_total (old : SShape.Run) (head tail : List Instr) (instruction : Instr)
    (split : old.shaped = head++instruction::tail)
    (sourcePC : (Word.execute head old.target).machine.pc = old.a.imageBase+13440)
    (target : FragmentV1Machine.State) (targetPC : target.machine.pc = old.a.imageBase+13440)
    (live : ReplayLive (replayRow 1988).live (Word.execute head old.target).machine target.machine)
    (memory : ReplayMemory old.a (replayRow 1988).live (Word.execute head old.target) target) :
    Nonempty (ScalarShadowPair old.a.imageBase (Word.execute head old.target) target (instruction::tail)) := by
  let source := Word.execute head old.target
  by_cases ordered : (source.machine.x 5).toNat ≤ (source.machine.x 7).toNat
  · exact scalar_shadow_pair old head tail instruction split sourcePC target targetPC ordered live memory
  · let start := (source.machine.x 5).toNat
    have inactive : source.machine.x 7 ≤ source.machine.x 5 := by
      simp only [BitVec.le_def]
      omega
    have equal (r : Fin 31) (member : r.val ∈ [6,5,7]) : source.machine.x r = target.machine.x r :=
      replay_live_register _ source.machine target.machine live r (replay_inline_input_live 1988 (by decide) (by decide +kernel) r member)
    have targetInactive : target.machine.x 7 ≤ target.machine.x 5 := by rw [←equal 7 (by decide),←equal 5 (by decide)]; exact inactive
    have word : source.machine.x 5 = BitVec.ofNat 64 start := by simp only [start,BitVec.ofNat_toNat,BitVec.setWidth_eq]
    let left : ScalarLoopWitness old.a.imageBase source start := {
      indices := scalarInactiveIndices
      checked := scalar_inactive_checked
      follows := scalar_inactive_follows old.a.imageBase source sourcePC
      cursor := (scalar_inactive_gp source 5).trans word
      pc := scalar_inactive_continuation old.a.imageBase source sourcePC inactive
      gp := fun r _ => scalar_inactive_gp source r }
    let right : ScalarLoopWitness old.a.imageBase target start := {
      indices := scalarInactiveIndices
      checked := scalar_inactive_checked
      follows := scalar_inactive_follows old.a.imageBase target targetPC
      cursor := (scalar_inactive_gp target 5).trans ((equal 5 (by decide)).symm.trans word)
      pc := scalar_inactive_continuation old.a.imageBase target targetPC targetInactive
      gp := fun r _ => scalar_inactive_gp target r }
    obtain ⟨remaining,sourceSplit,sourceSafe⟩ := scalar_actual_segment old head (instruction::tail) split left.indices left.checked left.follows
    exact ⟨⟨start,start,left,right,rfl,remaining,sourceSplit,sourceSafe⟩⟩

#print axioms scalar_shadow_pair_total
end SDscan.Split.InlineIdent
