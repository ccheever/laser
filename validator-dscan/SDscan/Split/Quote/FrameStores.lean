import SDscan.Split.Quote.LinkMonitor

/-! [inferred] Direct frame stores either save LR or target a separate
aligned private word. Dynamic nonframe stores retain a named obligation.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — protect actual saved links from ordinary private stores.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def frameStore (instruction : Instr) : Bool := match instruction with
  | .memory false _ _ base (.offset _) => base == 6
  | _ => false

def frameStoreCheck (instruction : Instr) : Bool := match instruction with
  | .memory false size rt base (.offset off) =>
    base != 6 || (decide (size = .x) && (rt == 30 || decide (off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904 ∧ off.toNat ∉ SPromote.Context.links)))
  | _ => true

def frameStoreChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4359-64*chunk))).all fun k => frameStoreCheck (Dead.code (64*chunk+k))

theorem frame_store_chunks : ∀ chunk : Fin 69, frameStoreChunk chunk.val = true := by decide +kernel

theorem frame_store_point (i : Nat) (bound : i < 4359) : frameStoreCheck (Dead.code i) = true := by
  have chunks := frame_store_chunks ⟨i/64,by omega⟩
  have offsetBound : i%64 < min 64 (4359-64*(i/64)) := by omega
  have cell := List.all_eq_true.mp chunks (i%64) (List.mem_range.mpr offsetBound)
  simpa only [show 64*(i/64)+i%64 = i by omega] using cell

theorem frame_store_outside (run : Run 2) (state : FragmentV1Machine.State) (instruction : Instr)
    (frame : state.machine.x 6 = run.a.frames) (direct : frameStore instruction = true)
    (checked : frameStoreCheck instruction = true) (notLink : ∀ off, linkSlot instruction ≠ some (false,off)) :
    ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores instruction state.machine →
      SPromote.Scope.Outside run.a.frames SPromote.Context.links address bytes := by
  cases instruction <;> simp only [frameStore] at direct <;> try contradiction
  case memory load size rt base mode =>
    cases load <;> cases mode <;> simp only [frameStore] at direct <;> try contradiction
    rename_i off
    have baseEq : base = 6 := beq_iff_eq.mp direct
    subst base
    have scalar : size = .x := by
      have cert : size = .x ∧ (rt = 30 ∨ (off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904 ∧ off.toNat ∉ SPromote.Context.links)) := by
        simpa [frameStoreCheck,beq_iff_eq] using checked
      exact cert.1
    subst size
    have rtNe : rt ≠ 30 := by
      intro equal
      subst rt
      exact notLink off rfl
    have conditions : off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904 ∧ off.toNat ∉ SPromote.Context.links := by
      have choices : rt = 30 ∨ (off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904 ∧ off.toNat ∉ SPromote.Context.links) := by
        simpa [frameStoreCheck,beq_iff_eq] using checked
      exact choices.resolve_left rtNe
    obtain ⟨alignment,bound,absent⟩ := conditions
    intro address bytes stored
    have pair : address = state.machine.x 6+off ∧ bytes = 8 := by
      simpa [Arm64.Conformance.stores,Arm64.address,Arm64.State.readX,Arm64.Size.bytes] using stored
    obtain ⟨rfl,rfl⟩ := pair
    rw [frame]
    let slot : Fin 3238 := ⟨off.toNat/8,by omega⟩
    have value : 8*slot.val = off.toNat := by dsimp only [slot]; omega
    have encoding : BitVec.ofNat 64 (8*slot.val) = off := by rw [value,BitVec.ofNat_toNat,BitVec.setWidth_eq]
    rw [←encoding]
    apply SPromote.Scope.direct_slot run.a.frames 3238 SPromote.Context.links run.entry.frameNoWrap
      (fun offset member => (SPromote.ProtectedMemory.link_bounds offset member).1)
      (fun offset member => (SPromote.ProtectedMemory.link_bounds offset member).2) slot
    simpa only [value] using absent

end SDscan.Split.Quote
