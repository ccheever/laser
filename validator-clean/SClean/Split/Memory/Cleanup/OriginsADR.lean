import SClean.Split.Memory.Cleanup.OriginsPaired

/-!
[inferred] The relocated pool ADR updates an ordinary register and leaves
all saved return-address facts intact.
-- @ref LLP 0002.003#34-producers — preserve pointer-origin facts through actual relocated pool construction.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem pool_adr_origins (run : Run) (source target : FragmentV1Machine.State) (context index : Nat)
    (pair : MachinePair run context index source target) (row : Demand.Row) (rt : Reg) (offset : Addr)
    (next : Option Instr) (values result : Symbolic.Pair)
    (ordinarySource : Links.ordinary (.adr false rt offset) = true)
    (names : (Links.atRow context index).known.all (fun pair => SPromote.OriginShape.allowed pair.1) = true)
    (edge : Links.edgeCheck (Links.atRow context index) row (.adr false rt offset) = true)
    (checked : Symbolic.step index row.out (.adr false rt offset) next values = some result)
    (successor : Nat × Nat) (member : successor ∈ (Demand.Row.successors row)) :
    (Links.atRow successor.1 successor.2).reachable = true ∧
      LinksSound.Holds (ControlExecution.origin (BitVec.ofNat 64 run.base) (run.target.machine.x 30)) run.a.frames
        (Links.atRow successor.1 successor.2) (Arm64.exec (.adr false rt offset) source.machine) ∧
      LinksSound.Holds (ControlExecution.targetOrigin run.a.imageBase (run.target.machine.x 30)) run.a.frames
        (Links.atRow successor.1 successor.2) (JointInterpretation.optional next target.machine) := by
  change (if (BitVec.ofNat 64 (4*index)+offset).toNat = 4*8985 ∧ rt.toNat < 31 then
    match next with
    | some (.adr false other otherOffset) =>
      if other = rt ∧ (BitVec.ofNat 64 (4*Position.point index)+otherOffset).toNat = 4*6027 then
        some ⟨Symbolic.update values.source rt.toNat (Symbolic.atom 3 0 0),Symbolic.update values.target rt.toNat (Symbolic.atom 4 0 0)⟩
      else none
    | _ => none
    else none) = some result at checked
  split at checked
  · rename_i sourceShape
    split at checked
    · rename_i discarded other otherOffset
      split at checked
      · rename_i targetShape
        obtain ⟨sameRegister,_targetShape⟩ := targetShape
        subst other
        let destination : Fin 31 := ⟨rt.toNat,sourceShape.2⟩
        have registerEq : rt = Recipe.reg destination := SPromote.PrivateForm.register rt sourceShape.2
        have ordinary : destination.val ≠ 30 := by
          intro same
          have rtEq : rt = 30 := BitVec.eq_of_toNat_eq same
          rw [rtEq] at ordinarySource
          contradiction
        rw [registerEq] at edge ⊢
        exact adr_origins _ _ run.a.frames _ row source.machine target.machine destination offset otherOffset ordinary names
          pair.sourceOrigins pair.targetOrigins edge successor member
      · contradiction
    · contradiction
  · contradiction

#print axioms pool_adr_origins
end SClean.Split.Memory.Cleanup
