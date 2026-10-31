import SDscan.Split.Quote.LocalFetch

/-! [inferred] Read-only prefixes preserve both raw bytes and initialization,
so the same explicit read event has the same permission afterward.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain initialized ghosts through every vector instruction.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

 def readOnly : Arm64.Instr → Bool
  | .memory false .. | .pair false .. => false
  | _ => true

 theorem no_stores (instruction : Arm64.Instr) (yes : readOnly instruction = true) (state : Arm64.State) :
    Arm64.Conformance.stores instruction state = [] := by
  cases instruction <;> try rfl
  case memory load size rt rn mode => cases load <;> simp_all [readOnly,Arm64.Conformance.stores]
  case pair load width rt rt2 rn mode => cases load <;> simp_all [readOnly,Arm64.Conformance.stores]

 theorem readOnly_initialized (instruction : Arm64.Instr) (yes : readOnly instruction = true)
    (state : FragmentV1Machine.State) : (Word.exec instruction state).initialized = state.initialized := by
  funext address
  simp only [Word.exec,FragmentV1Machine.written,no_stores instruction yes state.machine,List.any_nil,Bool.or_false]

 theorem readOnly_memory (instruction : Arm64.Instr) (yes : readOnly instruction = true) (state : Arm64.State) :
    (Arm64.exec instruction state).mem = state.mem := by
  funext address
  apply Arm64.Conformance.exec_frame
  intro base width member
  rw [no_stores instruction yes state] at member
  contradiction

 theorem readOnly_execute (code : List Arm64.Instr) (yes : ∀ instruction ∈ code, readOnly instruction = true)
    (state : FragmentV1Machine.State) :
    (Word.execute code state).machine.mem = state.machine.mem ∧
      (Word.execute code state).initialized = state.initialized := by
  induction code generalizing state with
  | nil => exact ⟨rfl,rfl⟩
  | cons instruction rest ih =>
    have one := yes instruction (List.mem_cons_self ..)
    have tail := ih (fun word member => yes word (List.mem_cons_of_mem instruction member)) (Word.exec instruction state)
    exact ⟨tail.1.trans (readOnly_memory instruction one state.machine),
      tail.2.trans (readOnly_initialized instruction one state)⟩

 theorem allowed_readOnly (code : List Arm64.Instr) (yes : ∀ instruction ∈ code, readOnly instruction = true)
    (state : FragmentV1Machine.State) (event : Lower.Access) :
    AccessAllowed (Word.execute code state) event ↔ AccessAllowed state event := by
  simp only [FragmentV1Machine.AccessAllowed,Word.execute_entry,(readOnly_execute code yes state).2]

 theorem read_slice (state : FragmentV1Machine.State) (base : Addr) (width offset count : Nat)
    (bound : offset+count ≤ width) (positive : 0 < count) (permission : AccessAllowed state ⟨true,base,width⟩) :
    AccessAllowed state ⟨true,base+BitVec.ofNat 64 offset,count⟩ := by
  obtain ⟨nowrap,region,member,regionWrap,lower,upper,initialized⟩ := permission
  change base.toNat+width ≤ 2^64 at nowrap
  change region.base.toNat ≤ base.toNat at lower
  change base.toNat+width ≤ region.base.toNat+region.bytes at upper
  change ∀ i, i < width → state.initialized (base+BitVec.ofNat 64 i) = true at initialized
  have sum : (base+BitVec.ofNat 64 offset).toNat = base.toNat+offset := Lower.add_toNat _ _ (by omega)
  refine ⟨?_,region,member,regionWrap,?_,?_,?_⟩
  · change (base+BitVec.ofNat 64 offset).toNat+count ≤ 2^64
    rw [sum]
    omega
  · change region.base.toNat ≤ (base+BitVec.ofNat 64 offset).toNat
    rw [sum]
    omega
  · change (base+BitVec.ofNat 64 offset).toNat+count ≤ region.base.toNat+region.bytes
    rw [sum]
    omega
  · intro i inside
    change i < count at inside
    change state.initialized ((base+BitVec.ofNat 64 offset)+BitVec.ofNat 64 i) = true
    rw [BitVec.add_assoc,←BitVec.ofNat_add]
    exact initialized (offset+i) (by omega)

#print axioms readOnly_execute
#print axioms read_slice
end SDscan.Split.Quote
