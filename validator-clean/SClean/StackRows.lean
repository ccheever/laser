import SClean.CopyDemand

/-!
[inferred] Keep SP's symbolic interpretation even when SP is absent from
ordinary data demand. The checked pure forms forbid SP writes, and bounded
private copies cannot target the SP location.
-- @ref LLP 0002.003#34-producers — retain the invariant needed by later instructions' SP operands.
-/
namespace SClean.StackRows
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem pure (row : Demand.Row) (instruction : Instr) (values next : Nat → Term)
    (environment : Environment) (frame : Addr) (state : Arm64.State) (summary effect : SPromote.Static.Effects)
    (compiled : Symbolic.executeScalar instruction values = some next)
    (raw : SPromote.Static.effects instruction = some summary) (form : PureForms.check instruction = true)
    (effectEq : Demand.effects row instruction = some effect)
    (uses : ∀ q ∈ effect.uses, q ∈ row.live) (carry : ∀ q ∈ row.out, q ∈ effect.definitions ∨ q ∈ row.live)
    (holds : Represents (fun q => q ∈ row.live ∨ q = 33) values environment frame state) :
    Represents (fun q => q ∈ row.out ∨ q = 33) next environment frame (Arm64.exec instruction state) := by
  have live := PureRows.interpret row instruction values next environment frame state summary effect compiled raw form effectEq uses carry holds
  have stack : Represents (fun q => q = 33) next environment frame (Arm64.exec instruction state) := by
    apply Unwritten.inactive (fun q => q ∈ row.live ∨ q = 33) (· = 33) instruction values next environment frame state holds
      (fun _ equal => Or.inr equal) ?_ compiled
    intro action checked q equal
    subst q
    exact PureForms.no_stack instruction values action checked form
  intro q member allowed
  exact member.elim (fun present => live q present allowed) (fun equal => stack q equal allowed)

theorem destination (operation : SPromote.CopyMachine.Copy 3238) : operation.pair.1 ≠ 33 := by
  cases operation with
  | move register input => change register.val ≠ 33; have := register.isLt; omega
  | load register slot => change register.val ≠ 33; have := register.isLt; omega
  | store register slot => change 100000+8*slot.val ≠ 33; omega

theorem copy (row : Demand.Row) (values : Nat → Term) (environment : Environment)
    (frame : Addr) (state : Arm64.State) (operation : SPromote.CopyMachine.Copy 3238)
    (frameBase : state.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (holds : Represents (CopyRows.before row) values environment frame state)
    (carry : ∀ q ∈ row.out, q ≠ operation.pair.1 → q ∈ row.live)
    (needed : operation.pair.1 ∈ row.out → operation.pair.2 ∈ row.live)
    (sourceValid : valid operation.pair.2 = true) :
    Represents (fun q => q ∈ row.out ∨ q = 33) (Symbolic.update values operation.pair.1 (values operation.pair.2)) environment frame
      (Arm64.exec operation.instruction state) := by
  apply CopyInterpretation.represents (CopyRows.before row) (fun q => q ∈ row.out ∨ q = 33) values environment frame state operation frameBase nowrap holds ?_ ?_ sourceValid
  · intro q member untouched
    exact member.elim (fun present => Or.inl (carry q present untouched)) Or.inr
  · intro member
    apply Or.inl
    apply needed
    exact member.resolve_right (destination operation)

#print axioms pure
#print axioms copy
end SClean.StackRows
