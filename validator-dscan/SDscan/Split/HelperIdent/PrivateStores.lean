import SDscan.Split.HelperIdent.Prefix

/-! [inferred] Literal private stores cannot alter a source byte. This
separation statement does not assume the local path is already safe.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — keep scalar lookahead tied to the immutable padded source.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase ScanSpec Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def frameOnly : Arm64.Instr → Bool
  | .memory false size _ rn (.offset off) => decide (rn = 6 ∧ off.toNat+size.bytes ≤ 25904)
  | .memory false .. | .pair false .. => false
  | _ => true

 theorem frameOnly_source (run : Run 0) (s : FragmentV1Machine.State) (base : s.machine.x 6 = run.a.frames)
    (i : Arm64.Instr) (checked : frameOnly i = true) (k : Nat) (kb : k < run.a.n+64) :
    (Word.exec i s).machine.mem (run.a.source+BitVec.ofNat 64 k) = s.machine.mem (run.a.source+BitVec.ofNat 64 k) := by
  apply Arm64.Conformance.exec_frame
  intro address bytes member j jb
  cases i <;> simp only [Arm64.Conformance.stores,List.not_mem_nil] at member <;> try contradiction
  case memory load size rt rn mode =>
    cases load with
    | true => simp [Arm64.Conformance.stores] at member
    | false =>
      cases mode <;> simp only [frameOnly] at checked <;> try contradiction
      rename_i offset
      obtain ⟨rfl,bound⟩ := of_decide_eq_true checked
      have found := List.mem_singleton.mp member
      cases found
      change run.a.source+BitVec.ofNat 64 k ≠ s.machine.x 6+offset+BitVec.ofNat 64 j
      rw [base]
      have same : run.a.frames+offset+BitVec.ofNat 64 j = run.a.frames+BitVec.ofNat 64 (offset.toNat+j) := by
        rw [BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq,BitVec.add_assoc]
      rw [same]
      exact source_frame_ne run k _ kb (by omega)
  case pair load width rt rt2 rn mode =>
    cases load with
    | true => simp [Arm64.Conformance.stores] at member
    | false => contradiction

 theorem frameOnly_input (run : Run 0) (code : List Arm64.Instr) (s : FragmentV1Machine.State)
    (base : s.machine.x 6 = run.a.frames) (checked : code.all frameOnly = true)
    (reserved : ∀ i ∈ code, ReservedInstruction i) :
    ∀ k, k < run.a.n+64 → byteAt (Word.execute code s).machine.mem run.a.source k = byteAt s.machine.mem run.a.source k := by
  induction code generalizing s with
  | nil => intro _ _; rfl
  | cons i rest ih =>
    simp only [List.all_cons,Bool.and_eq_true] at checked
    have fields := reserved i (List.mem_cons_self) s.machine
    have tail := ih (Word.exec i s) (fields.2.1.trans base) checked.2
      (fun j member => reserved j (List.mem_cons_of_mem _ member))
    intro k kb
    exact (tail k kb).trans (frameOnly_source run s base i checked.1 k kb)

#print axioms frameOnly_input
end SDscan.Split.HelperIdent
