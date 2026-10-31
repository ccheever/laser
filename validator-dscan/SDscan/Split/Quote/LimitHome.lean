import SDscan.Split.Quote.LimitChecks
import SDscan.Split.Quote.SourceHomeFrame

/-! [inferred] The scan-line end home is bounded whenever initialized;
its only defining payloads are the root line end or the preserved x9.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — carry the actual trimmed end through private memory.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def LimitHome (run : Run 2) (state : FragmentV1Machine.State) : Prop :=
  state.initialized (run.a.frames+0x43c0) = true → (state.machine.mem.readLE (run.a.frames+0x43c0) 8).toNat ≤ run.a.n

def KnownLimit (run : Run 2) (state : FragmentV1Machine.State) : Prop := ∀ i,
  limitRegion i = true → state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) → (state.machine.x 9).toNat ≤ run.a.n

structure LimitState (run : Run 2) (state : FragmentV1Machine.State) : Prop where
  home : LimitHome run state
  known : KnownLimit run state

def EndStoreInvariant (run : Run 2) : Prop := ∀ state i,
  SourceReachable run state → i < 4359 → state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) →
  frameStore (Dead.code i) = false →
  ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores (Dead.code i) state.machine →
    SPromote.Scope.Outside run.a.frames [0x43c0] address bytes

def RootLimitInvariant (run : Run 2) : Prop := ∀ state,
  SourceReachable run state → state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*704) → (state.machine.x 15).toNat ≤ run.a.n

theorem frame_store_form (instruction : Instr) (checked : frameStore instruction = true) :
    ∃ size rt off, instruction = .memory false size rt 6 (.offset off) := by
  cases instruction <;> simp only [frameStore] at checked <;> try contradiction
  case memory load size rt base mode =>
    cases load <;> cases mode <;> simp only [frameStore] at checked <;> try contradiction
    rename_i off
    have same : base = 6 := beq_iff_eq.mp checked
    subst base
    exact ⟨size,rt,off,rfl⟩

theorem initial_limit_home (run : Run 2) : LimitHome run (sourceInitial run) := by
  intro initialized
  have absent : (sourceInitial run).initialized (run.a.frames+0x43c0) = false := by
    apply SClean.Split.Memory.Source.entry_frame_uninitialized run.a run.memory run.contract
    have nowrap := run.entry.frameNoWrap
    change run.a.frames.toNat+25904 ≤ 2^64 at nowrap
    have address : (run.a.frames+(0x43c0 : Addr)).toNat = run.a.frames.toNat+0x43c0 := Lower.add_toNat run.a.frames 0x43c0 (by omega)
    change run.a.frames.toNat ≤ (run.a.frames+0x43c0).toNat ∧ (run.a.frames+0x43c0).toNat < run.a.frames.toNat+25904
    rw [address]
    omega
  rw [absent] at initialized
  contradiction

theorem LimitHome.after_frame (run : Run 2) (s t : FragmentV1Machine.State) (before : LimitHome run s)
    (frame : ∀ byte, byte < 8 →
      t.machine.mem (run.a.frames+0x43c0+BitVec.ofNat 64 byte) = s.machine.mem (run.a.frames+0x43c0+BitVec.ofNat 64 byte) ∧
      t.initialized (run.a.frames+0x43c0+BitVec.ofNat 64 byte) = s.initialized (run.a.frames+0x43c0+BitVec.ofNat 64 byte)) :
    LimitHome run t := by
  intro initialized
  have first : t.initialized (run.a.frames+0x43c0) = s.initialized (run.a.frames+0x43c0) := by simpa using (frame 0 (by decide)).2
  have known := before (first.symm.trans initialized)
  have equal := Lower.readLE_congr t.machine.mem s.machine.mem (run.a.frames+0x43c0) 8 (fun byte small => (frame byte small).1)
  rw [equal]
  exact known

theorem limit_home_store (run : Run 2) (state : FragmentV1Machine.State) (frame : state.machine.x 6 = run.a.frames)
    (rt : Fin 31) (bound : (state.machine.x rt).toNat ≤ run.a.n) :
    LimitHome run (Word.exec (.memory false .x (Recipe.reg rt) 6 (.offset 0x43c0)) state) := by
  intro _initialized
  have value := SPromote.Ghost.spilled_value state.machine rt 0x43c0
  rw [frame] at value
  change ((Arm64.exec _ state.machine).mem.readLE _ 8).toNat ≤ _
  simp only [BitVec.ofNat_eq_ofNat] at value
  exact Nat.le_trans (Nat.le_of_eq (congrArg BitVec.toNat value)) bound

theorem limit_store_form (i : Nat) (bound : i < 4359) (notRoot : i ≠ 704)
    (size : Size) (rt : Reg) (off : Addr) (actual : Dead.code i = .memory false size rt 6 (.offset off)) :
    (off = 0x43c0 ∧ limitRegion i = true ∧ Dead.code i = .memory false .x 9 6 (.offset 0x43c0)) ∨
      (off ≠ 0x43c0 ∧ size = .x ∧ off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904) := by
  have checked := (Bool.and_eq_true_iff.mp (limit_point i bound)).2
  rw [actual] at checked
  by_cases home : off = 0x43c0
  · apply Or.inl
    have branches : i = 704 ∨ (limitRegion i = true ∧ limitStore (Dead.code i) = true) := by
      simpa [home,actual,beq_iff_eq] using checked
    have kept := branches.resolve_left notRoot
    exact ⟨home,kept.1,of_decide_eq_true kept.2⟩
  · apply Or.inr
    have negative : (off == (0x43c0 : Addr)) = false := Bool.eq_false_of_ne_true (by
      intro yes
      exact home (beq_iff_eq.mp yes))
    have numeric : size = .x ∧ off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904 := by
      simp only [show ((6 : Reg) != 6) = false from rfl,Bool.false_or,negative,Bool.false_eq_true,ite_false] at checked
      exact of_decide_eq_true checked
    exact ⟨home,numeric⟩

end SDscan.Split.Quote
