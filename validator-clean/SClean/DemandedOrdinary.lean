import SClean.OrdinaryRows

/-!
[inferred] Actual ordinary execution now consumes checked source effects,
uses, carries and data/link separation. The only link-form premise identifies
saved-LR slots; it is a typed fact checked separately on the concrete image.
-- @ref LLP 0002.003#34-producers — close ordinary live-value semantics without interpreting dead registers.
-/
namespace SClean.DemandedOrdinary
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem interpret (row : Demand.Row) (instruction : Instr) (values next : Nat → Term)
    (environment : Environment) (frame : Addr) (state : Arm64.State)
    (frameBase : state.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (holds : Represents (CopyRows.before row) values environment frame state)
    (valid : DemandSound.CheckedEffects row instruction) (data : row.out.all DataDemand.data = true)
    (linkForm : ∀ load offset, instruction = .memory load .x 30 6 (.offset offset) → offset.toNat ∈ Links.proposal.links)
    (form : PureForms.check instruction = true) (checked : Symbolic.ordinary instruction values = some next) :
    Represents (fun q => q ∈ row.out ∨ q = 33) next environment frame (Arm64.exec instruction state) := by
  apply OrdinaryRows.ordinary row instruction values next environment frame state frameBase nowrap holds ?_ ?_ form checked
  · intro load rt offset same physical aligned bounded
    let register : Fin 31 := ⟨rt.toNat,physical⟩
    let slot : Fin 3238 := ⟨offset.toNat/8,bounded⟩
    have numeric : 8*slot.val = offset.toNat := by dsimp [slot]; omega
    have offsetEq : BitVec.ofNat 64 (8*slot.val) = offset := by rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
    have registerEq : Recipe.reg register = rt := by apply BitVec.eq_of_toNat_eq; rw [Recipe.reg_toNat]
    have canonical : instruction = .memory load .x (Recipe.reg register) 6 (.offset (BitVec.ofNat 64 (8*slot.val))) := by
      rw [registerEq,offsetEq]; exact same
    have typed : DemandSound.CheckedEffects row (.memory load .x (Recipe.reg register) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) := canonical ▸ valid
    by_cases ordinary : register.val ≠ 30
    · cases load with
      | true =>
        have result := CopyDemand.load row register slot ordinary typed
        simpa [numeric,register] using result
      | false =>
        have result := CopyDemand.store row register slot ordinary typed
        simpa [numeric,register] using result
    · have value : register.val = 30 := Classical.not_not.mp ordinary
      have registerLink : Recipe.reg register = 30 := by apply BitVec.eq_of_toNat_eq; rw [Recipe.reg_toNat,value]; rfl
      rw [registerLink] at typed
      have linked : 8*slot.val ∈ Links.proposal.links := by
        rw [numeric]
        exact linkForm load offset (by rw [←registerEq,registerLink] at same; exact same)
      have result := CopyDemand.link row load slot typed data linked
      simpa [numeric,register,show rt.toNat = 30 from value] using result
  · intro summary raw checkedForm result compiled
    exact StackRows.pure row instruction values result environment frame state summary ⟨row.uses,row.definitions⟩
      compiled raw checkedForm valid.effect valid.uses valid.carry holds

#print axioms interpret
end SClean.DemandedOrdinary
