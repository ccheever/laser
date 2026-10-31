import SDscan.Split.Quote.RootEndData
import SDscan.Split.Quote.CallGraph.Trace

/-! [inferred] Carry the root's actual numeric end through private spills.
The only value-producing premise is the bounded trim result at its reload.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — distinguish dead pre-trim x15 from later live saved ends.
-/
namespace SDscan.Split.Quote.RootEnd
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def Meaning (run : Run 2) (facts : Facts) (state : FragmentV1Machine.State) : Prop :=
  (facts.register = true → (state.machine.x 15).toNat ≤ run.a.n) ∧
  (facts.saved = true → (state.machine.mem.readLE (run.a.frames+0x4aa0) 8).toNat ≤ run.a.n)
def StoreInvariant (run : Run 2) : Prop := ∀ state i, SourceReachable run state → i < 4359 →
  state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) → frameStore (Dead.code i) = false →
  ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores (Dead.code i) state.machine →
    SPromote.Scope.Outside run.a.frames [0x4aa0] address bytes
def TrimResultInvariant (run : Run 2) : Prop := ∀ state, SourceReachable run state →
  state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*128) →
    (state.machine.mem.readLE (run.a.frames+0x450) 8).toNat ≤ run.a.n

theorem preserves_sound (instruction : Instr) (checked : preserves instruction = true) (state : Arm64.State) :
    (Arm64.exec instruction state).x 15 = state.x 15 := by
  cases instruction
  all_goals first | rfl | (apply scalar_preserves_register; simpa only [preserves] using checked) | skip
  case branch link off => cases link <;> rfl
  case vecToGP width bits rd rn index =>
    have different : rd ≠ 15 := by simpa [preserves,beq_iff_eq] using checked
    change (state.write width rd _).x 15 = _
    apply SPromote.SummarySound.register_write_frame
    intro equal
    exact different (BitVec.eq_of_toNat_eq equal.symm)

theorem load_form (instruction : Instr) (checked : loadSaved instruction = true) :
    instruction = .memory true .x 15 6 (.offset 0x4aa0) := by
  cases instruction <;> simp only [loadSaved] at checked <;> try contradiction
  case memory load size rt base mode =>
    cases load <;> cases size <;> cases mode <;> simp only [loadSaved] at checked <;> try contradiction
    rename_i off
    have parts := Bool.and_eq_true_iff.mp checked
    have registers := Bool.and_eq_true_iff.mp parts.1
    rw [beq_iff_eq.mp registers.1,beq_iff_eq.mp registers.2,beq_iff_eq.mp parts.2]

theorem store_form (instruction : Instr) (checked : storeSaved instruction = true) :
    instruction = .memory false .x 15 6 (.offset 0x4aa0) := by
  cases instruction <;> simp only [storeSaved] at checked <;> try contradiction
  case memory load size rt base mode =>
    cases load <;> cases size <;> cases mode <;> simp only [storeSaved] at checked <;> try contradiction
    rename_i off
    have parts := Bool.and_eq_true_iff.mp checked
    have registers := Bool.and_eq_true_iff.mp parts.1
    rw [beq_iff_eq.mp registers.1,beq_iff_eq.mp registers.2,beq_iff_eq.mp parts.2]

theorem direct_checked : (List.range 4359).all directCheck = true := by decide +kernel

theorem direct_form (i : Nat) (bound : i < 4359) (size : Size) (rt : Reg) (off : Addr)
    (actual : Dead.code i = .memory false size rt 6 (.offset off))
    (notSaved : storeSaved (Dead.code i) = false) :
    size = .x ∧ off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904 ∧ off ≠ 0x4aa0 := by
  have checked := List.all_eq_true.mp direct_checked i (List.mem_range.mpr bound)
  rw [directCheck,actual] at checked
  have parts := Bool.and_eq_true_iff.mp (by simpa only [show ((6 : Reg) == 6) = true from rfl,ite_true] using checked)
  obtain ⟨rfl,alignment,extent⟩ := of_decide_eq_true parts.1
  refine ⟨rfl,alignment,extent,?_⟩
  intro same
  have register : rt = 15 := by simpa [same] using parts.2
  simp [actual,storeSaved,same,register] at notSaved

end SDscan.Split.Quote.RootEnd
