import SDscan.Split.Quote.SourceHomeChecks
import SDscan.Split.Quote.StoreSurface

/-! [inferred] Direct frame stores protect source descriptor homes except
their two exact defining stores. Only nonframe store provenance remains.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — frame canonical source descriptor words through actual stores.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def ProtectedStoreInvariant (run : Run 2) : Prop := ∀ state i,
  SourceReachable run state → i < 4359 → state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) →
  frameStore (Dead.code i) = false →
  ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores (Dead.code i) state.machine →
    SPromote.Scope.Outside run.a.frames protectedHomes address bytes

theorem scope_mono (frame : Addr) (left right : List Nat) (address : Addr) (bytes : Nat)
    (scope : SPromote.Scope.Outside frame left address bytes) (included : ∀ offset ∈ right, offset ∈ left) :
    SPromote.Scope.Outside frame right address bytes := by
  intro byte small offset member other bound
  exact scope byte small offset (included offset member) other bound

theorem protected_link_stores (run : Run 2) (stores : ProtectedStoreInvariant run) : LinkStoreInvariant run := by
  apply link_stores_of_indirect run
  intro state i reached bound pc notFrame address bytes stored
  exact scope_mono run.a.frames protectedHomes SPromote.Context.links address bytes
    (stores state i reached bound pc notFrame address bytes stored) (by intro offset member; exact List.mem_append_left _ member)

theorem source_home_bounds : ∀ offset ∈ sourceHomes, offset%8 = 0 ∧ offset+8 ≤ 25904 := by decide +kernel

theorem source_home_outside (run : Run 2) (stores : ProtectedStoreInvariant run) (state : FragmentV1Machine.State)
    (i : Nat) (reached : SourceReachable run state) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (notRoot : i ≠ 0) (notCopy : i ≠ 701) :
    ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores (Dead.code i) state.machine →
      SPromote.Scope.Outside run.a.frames sourceHomes address bytes := by
  by_cases direct : frameStore (Dead.code i) = true
  · have checked := (Bool.and_eq_true_iff.mp (source_home_point i bound)).2
    generalize actual : Dead.code i = instruction at direct checked ⊢
    cases instruction <;> simp only [frameStore] at direct <;> try contradiction
    case memory load size rt base mode =>
      cases load <;> cases mode <;> simp only [frameStore] at direct <;> try contradiction
      rename_i off
      have baseEq : base = 6 := beq_iff_eq.mp direct
      subst base
      have alternatives : i = 0 ∨ i = 701 ∨ (size = .x ∧ off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904 ∧ off.toNat ∉ sourceHomes) := by
        simpa [beq_iff_eq,or_assoc] using checked
      have conditions := (alternatives.resolve_left notRoot).resolve_left notCopy
      obtain ⟨rfl,alignment,extent,absent⟩ := conditions
      intro address bytes stored
      have pair : address = state.machine.x 6+off ∧ bytes = 8 := by
        simpa [Arm64.Conformance.stores,Arm64.address,Arm64.State.readX,Arm64.Size.bytes] using stored
      obtain ⟨rfl,rfl⟩ := pair
      rw [reached.frame run state]
      let slot : Fin 3238 := ⟨off.toNat/8,by omega⟩
      have numeric : 8*slot.val = off.toNat := by dsimp only [slot]; omega
      have encoding : BitVec.ofNat 64 (8*slot.val) = off := by rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
      rw [←encoding]
      apply SPromote.Scope.direct_slot run.a.frames 3238 sourceHomes run.entry.frameNoWrap
        (fun offset member => (source_home_bounds offset member).1)
        (fun offset member => (source_home_bounds offset member).2) slot
      simpa only [numeric] using absent
  · intro address bytes stored
    exact scope_mono run.a.frames protectedHomes sourceHomes address bytes
      (stores state i reached bound pc (Bool.eq_false_of_ne_true direct) address bytes stored)
      (by intro offset member; exact List.mem_append_right _ member)

theorem home_slot_frame (frame : Addr) (home : Nat) (state : FragmentV1Machine.State) (instruction : Instr)
    (outside : ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores instruction state.machine →
      SPromote.Scope.Outside frame [home] address bytes) (byte : Nat) (small : byte < 8) :
    (Word.exec instruction state).machine.mem (frame+BitVec.ofNat 64 home+BitVec.ofNat 64 byte) =
      state.machine.mem (frame+BitVec.ofNat 64 home+BitVec.ofNat 64 byte) ∧
    (Word.exec instruction state).initialized (frame+BitVec.ofNat 64 home+BitVec.ofNat 64 byte) =
      state.initialized (frame+BitVec.ofNat 64 home+BitVec.ofNat 64 byte) := by
  apply SPromote.MemoryFrame.exec_frame (fun address => address = frame+BitVec.ofNat 64 home+BitVec.ofNat 64 byte) instruction state ?_ _ rfl
  intro location same address bytes stored written writtenBound
  subst location
  simpa only [BitVec.ofNat_add,BitVec.add_assoc] using ((outside address bytes stored) written writtenBound home (by simp) byte small).symm

end SDscan.Split.Quote
