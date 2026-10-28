import SPromote.ReloadReserved
import SPromote.OriginMachine
import SPromote.CallResources

/-!
[inferred] Return reloads restore data registers while preserving pointer origins.
-- @ref LLP 0002.003#118-s4-the-route — share real caller-reload framing and origin transport.
-/
namespace SPromote.ReturnResources
open Validator Showcase.FragmentV1 Lower.FragmentV1 CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem origins (index : Nat) (values : Nat → Addr) (frame : Addr) (facts : Links.Facts)
    (state : Arm64.State) (frameBase : state.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (names : facts.known.all (fun pair => OriginShape.allowed pair.1) = true)
    (holds : Links.Holds values frame facts state) :
    Links.Holds values frame facts (Lower.execList ((Transfers.reloads index).map Copy.instruction) state) := by
  apply OriginMachine.copy_sequence values frame facts state (Transfers.reloads index) frameBase nowrap
    (ActualTransfers.valid index).reloadSafe _ holds
  intro operation member
  exact OriginMachine.unprotected_absent facts names operation.pair.1
    ((ActualTransfers.valid index).unprotected operation (List.mem_append_right _ member))

theorem constants (position : Nat) (row : Context.Row)
    (valid : Checked.RowValid position row (.branchReg 30 true)) (context index : Nat)
    (member : (context,index) ∈ row.successors) :
    (Abstract.atIndex index).reachable = true ∧ (Abstract.atIndex index).constants = [] := by
  have checked := valid.constants
  change row.successors.all (fun (_,next) =>
    (Abstract.atIndex next).reachable && decide ((Abstract.atIndex next).constants = [])) = true at checked
  have follows := List.all_eq_true.mp checked (context,index) member
  simpa only [Bool.and_eq_true,decide_eq_true_eq] using follows

theorem pointer (facts : Links.Facts) (row : Context.Row) (values : Nat → Addr)
    (frame : Addr) (state : Arm64.State) (parent call : Nat)
    (selected : (Context.frame row.context).parent = some (parent,call))
    (checked : Links.returnCheck facts row (.branchReg 30 true) = true)
    (holds : Links.Holds values frame facts state) : state.x 30 = values (call+1) := by
  change (Abstract.lookup 30 facts.known == some (((Context.frame row.context).parent.map (fun pair => pair.2+1)).getD 0)) = true at checked
  have known : Abstract.lookup 30 facts.known = some (call+1) := by
    simpa only [selected,Option.map_some,Option.getD_some,beq_iff_eq] using checked
  exact (WordView.register 3238 frame state (30 : Fin 31)).symm.trans (holds 30 (call+1) known)

theorem pc (index : Nat) (code : Addr) (state : FragmentV1Machine.State)
    (pc : state.machine.pc = code+BitVec.ofNat 64 (4*Target.returnLanding index))
    (bound : index < 8967) :
    (Word.execute ((Transfers.reloads index).map Copy.instruction) state).machine.pc =
      code+BitVec.ofNat 64 (4*Target.point (index+1)) := by
  rw [Word.execute_machine,Recipe.linear_pc _ state.machine (ActualTransfers.copy_linear _),List.length_map,
    Transfers.reload_length,pc]
  have endpoint : Target.returnLanding index+(Target.callAt index).length = Target.point (index+1) := by
    have point := (Points.point_bounds index bound).2
    simp only [Target.returnLanding]
    omega
  rw [BitVec.add_assoc,←BitVec.ofNat_add,←Nat.mul_add,endpoint]

#print axioms origins
#print axioms pointer
end SPromote.ReturnResources
