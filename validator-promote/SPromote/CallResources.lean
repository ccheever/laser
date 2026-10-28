import SPromote.CopyRegisters
import SPromote.CopySafety
import SPromote.OriginMachine
import SPromote.Stack
import SPromote.Checked

/-!
[inferred] Resource facts shared by complete call/return steps: exact saved
locations, initialization of every crossing value, and origin preservation.
-- @ref LLP 0002.003#118-s4-the-route — derive suspended-call resources from emitted stores.
-/
namespace SPromote.CallResources
open Validator Showcase.FragmentV1 Lower.FragmentV1 CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem save_is_store (index : Nat) (operation : Copy 3238) (member : operation ∈ Transfers.saves index) :
    ∃ input slot, operation = .store input slot := by
  obtain ⟨location,_,rfl⟩ := List.mem_map.mp member
  exact ⟨_,_,rfl⟩

theorem saved_location (index location : Nat) (member : location ∈ Target.callAt index) :
    ∃ input slot, Copy.store input slot ∈ Transfers.saves index ∧ 100000+8*slot.val = location := by
  have symbolic : (location,Static.plan location) ∈ Context.saves index :=
    List.mem_map.mpr ⟨location,member,rfl⟩
  rw [←(ActualTransfers.valid index).savePairs] at symbolic
  obtain ⟨operation,operationMember,equal⟩ := List.mem_map.mp symbolic
  obtain ⟨input,slot,rfl⟩ := save_is_store index operation operationMember
  exact ⟨input,slot,operationMember,congrArg Prod.fst equal⟩

theorem initializes (index : Nat) (frame : Addr) (state : FragmentV1Machine.State)
    (base : state.machine.x 6 = frame) (location : Nat) (member : location ∈ Target.callAt index) :
    SlotInitialized (Word.execute ((Transfers.saves index).map Copy.instruction) state)
      (frame+BitVec.ofNat 64 (location-100000)) := by
  obtain ⟨input,slot,stored,offset⟩ := saved_location index location member
  have same : location-100000 = 8*slot.val := by omega
  rw [same]
  exact CopySafety.spill_sequence_initializes frame state (Transfers.saves index) input slot
    (Transfers.saves_base_safe index) base stored

theorem preserves_origins (index : Nat) (values : Nat → Addr) (frame : Addr)
    (facts : Links.Facts) (state : Arm64.State) (base : state.x 6 = frame)
    (nowrap : frame.toNat+25904 ≤ 2^64)
    (names : facts.known.all (fun pair => OriginShape.allowed pair.1) = true)
    (holds : Links.Holds values frame facts state) :
    Links.Holds values frame facts (Lower.execList ((Transfers.saves index).map Copy.instruction) state) := by
  apply OriginMachine.copy_sequence values frame facts state (Transfers.saves index) base nowrap
    (Transfers.saves_base_safe index) _ holds
  intro operation member
  apply OriginMachine.unprotected_absent facts names operation.pair.1
  exact (ActualTransfers.valid index).unprotected operation (List.mem_append_left _ member)

theorem push_cases (child context index parent call : Nat)
    (selected : (Context.frame child).parent = some (context,index))
    (suspended : Stack.Suspended child parent call) :
    (parent = context ∧ call = index) ∨ Stack.Suspended context parent call := by
  cases suspended with
  | parent _ parent call other =>
    have same := Prod.mk.inj (Option.some.inj (other.symm.trans selected))
    exact Or.inl same
  | older _ current site parent call other rest =>
    have same := Prod.mk.inj (Option.some.inj (other.symm.trans selected))
    cases same.1
    exact Or.inr rest

theorem call_constants (position : Nat) (row : Context.Row) (offset : Addr)
    (valid : Checked.RowValid position row (.branch true offset)) (context index : Nat)
    (member : (context,index) ∈ row.successors) :
    (Abstract.atIndex index).reachable = true ∧ (Abstract.atIndex index).constants = [] := by
  have checked := valid.constants
  change row.successors.all (fun (_,next) =>
    (Abstract.atIndex next).reachable && decide ((Abstract.atIndex next).constants = [])) = true at checked
  have follows := List.all_eq_true.mp checked (context,index) member
  simpa only [Bool.and_eq_true,decide_eq_true_eq] using follows

theorem branch_frame (state : Arm64.State) (offset : Addr) :
    (Arm64.exec (.branch true offset) state).sp = state.sp ∧
    (Arm64.exec (.branch true offset) state).v = state.v ∧
    ∀ register : Fin 31, register ≠ 30 → (Arm64.exec (.branch true offset) state).x register = state.x register := by
  refine ⟨?_,?_,?_⟩
  · simp [Arm64.exec,Arm64.State.writeX]
  · simp [Arm64.exec,Arm64.State.writeX]
  · intro register different
    change (state.writeX 30 (state.pc+4)).x register = _
    rw [show (30 : Arm64.Reg) = Recipe.reg 30 from rfl]
    exact Recipe.write_reg_other state 30 register _ different

theorem save_pc (index : Nat) (frame : Addr) (state : FragmentV1Machine.State)
    (pc : state.machine.pc = frame+BitVec.ofNat 64 (4*Target.point index)) :
    (Word.execute ((Transfers.saves index).map Copy.instruction) state).machine.pc =
      frame+BitVec.ofNat 64 (4*(Target.point index+(Target.callAt index).length)) := by
  rw [Word.execute_machine,Recipe.linear_pc _ _ (ActualTransfers.copy_linear _),pc,
    List.length_map,Transfers.save_length]
  simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]

#print axioms initializes
#print axioms preserves_origins
end SPromote.CallResources
