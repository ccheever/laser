/- [observed] Local adaptation of the source-only descriptor monitor in the concurrent sc-dscan-helper worktree, 2026-10-31. Checked here independently; no other SDscan row module is imported. -/
import SDscan.Split.Line.ScalarTyping.TypeChecks

/-! [inferred] Logical interfaces to the finite descriptor certificate.
The checker is a proposition proved by kernel reduction; this module exposes
its particular slot and register facts without evaluating whole executions.
-- @ref LLP 0002.003#34-producers — separate certificate data from its semantic interpretation.
-/
namespace SDscan.Split.Line.ScalarTyping.Typing
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

@[simp] theorem tag_zero (env : Environment) (value : Addr) : Tag env 0 value := by trivial

 theorem reg_member (r : Row) (register : Nat) (nonzero : regType r register ≠ 0) :
    (register,regType r register) ∈ r.regs := by
  unfold regType at nonzero ⊢
  cases found : r.regs.find? (·.1 == register) with
  | none => simp [found] at nonzero
  | some pair =>
    have member := List.mem_of_find?_eq_some found
    have equal := List.find?_some found
    have key : pair.1 = register := by simpa only [beq_iff_eq] using equal
    simpa only [found,Option.map_some,Option.getD_some,←key] using member

 theorem slot_member (offset : Nat) (nonzero : slotType offset ≠ 0) :
    (offset,slotType offset) ∈ proposal.slots := by
  unfold slotType at nonzero ⊢
  cases found : proposal.slots.find? (·.1 == offset) with
  | none => simp [found] at nonzero
  | some pair =>
    have member := List.mem_of_find?_eq_some found
    have equal := List.find?_some found
    have key : pair.1 = offset := by simpa only [beq_iff_eq] using equal
    simpa only [found,Option.map_some,Option.getD_some,←key] using member

 theorem metadata :
    (proposal.entries.size = proposal.returns.size ∧ proposal.entries.size = 18) ∧
    (∀ cell ∈ proposal.slots, (cell.1%8 = 0 ∧ cell.1+8 ≤ 25904 ∧ cell.1 ∉ SPromote.Context.proposal.taken) ∧ validTag cell.2 = true) ∧
    (proposal.slots.map (·.1)).Nodup ∧ (row 0).reachable = true ∧
    (∀ pair ∈ (row 0).regs, pair = (0,1) ∨ pair = (1,2) ∨ pair = (30,100)) := by
  have checked := metadata_checked
  simp only [metadataCheck,Bool.and_eq_true,decide_eq_true_eq,List.all_eq_true] at checked
  exact ⟨checked.1.1.1.1,checked.1.1.1.2,checked.1.1.2,checked.1.2,checked.2⟩

 theorem row_checked (index : Nat) (bound : index < 4359) (reached : (row index).reachable = true) :
    (SPromote.Static.effects (instruction index)).isSome = true ∧
    memoryForm (instruction index) = true ∧ SClean.RegisterPath.noWriteback (instruction index) = true ∧
    (∀ pair ∈ (row index).regs, pair.1 < 31 ∧ validTag pair.2 = true) ∧
    storeCheck (instruction index) (row index) = true ∧ controlCheck index (instruction index) (row index) = true ∧
    (∀ point ∈ next index (instruction index) (row index), point ∈ (row index).next) ∧
    (∀ point ∈ (row index).next, point < 4359 ∧ (row point).reachable = true ∧
      ∀ pair ∈ (row point).regs, afterType index (instruction index) (row index) pair.1 = pair.2) := by
  have checked := checked index bound
  simp only [check,reached,Bool.not_true,Bool.false_or,Bool.and_eq_true,List.all_eq_true,decide_eq_true_eq,
    List.contains_iff_mem,beq_iff_eq] at checked
  refine ⟨checked.1.1.1.1.1.1.1,checked.1.1.1.1.1.1.2,checked.1.1.1.1.1.2,
    checked.1.1.1.1.2,checked.1.1.1.2,checked.1.1.2,checked.1.2,?_⟩
  intro point member
  have next := checked.2 point member
  exact ⟨next.1.1,next.1.2,next.2⟩

 theorem read_register (env : Environment) (r : Row) (s : Arm64.State)
    (registers : Registers env r s) (valid : ∀ pair ∈ r.regs, pair.1 < 31)
    (q : Reg) : Tag env (regType r q.toNat) (s.readX q) := by
  by_cases physical : q.toNat < 31
  · simpa only [State.readX,physical,↓reduceDIte] using registers ⟨q.toNat,physical⟩
  · have unknown : regType r q.toNat = 0 := by
      by_cases zero : regType r q.toNat = 0
      · exact zero
      · have member := reg_member r q.toNat zero
        exact False.elim (physical (valid _ member))
    rw [unknown]
    trivial

 theorem load_home (env : Environment) (s : FragmentV1Machine.State) (homes : Homes env s)
    (base : s.machine.x 6 = env.input.frames) (offset : Addr)
    (safe : AccessAllowed s ⟨true,s.machine.x 6+offset,8⟩) :
    Tag env (slotType offset.toNat) (s.machine.mem.readLE (s.machine.x 6+offset) 8) := by
  by_cases zero : slotType offset.toNat = 0
  · rw [zero]; trivial
  · have member := slot_member offset.toNat zero
    obtain ⟨nowrap,region,regionMember,regionWrap,lower,upper,initialized⟩ := safe
    have initialized := initialized 0 (by change 0 < 8; omega)
    change s.initialized (s.machine.x 6+offset+0#64) = true at initialized
    rw [BitVec.add_zero] at initialized
    have value := homes (offset.toNat,slotType offset.toNat) member
    simp only [BitVec.ofNat_toNat,BitVec.setWidth_eq] at value
    rw [base] at initialized ⊢
    exact value initialized

#print axioms row_checked
#print axioms load_home
end SDscan.Split.Line.ScalarTyping.Typing
