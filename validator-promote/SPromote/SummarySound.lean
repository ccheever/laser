import SPromote.Static
import Validator.Lower.FragmentV1.Registers

/-!
[inferred] The typed read/write summaries are semantic obligations, not just
agreement with a disassembler. Memory writeback forms are explicitly excluded
from this scalar summary API; the fixed source uses offset addressing only.
-- @ref LLP 0002.003#118-s4-the-route — justify unchanged-instruction register framing under the checked coloring.
-/
namespace SPromote.SummarySound
open Validator Showcase.FragmentV1 Lower.FragmentV1 Static

@[simp] theorem mem_insert (q value : Nat) (values : List Nat) :
    q ∈ Static.insert value values ↔ q = value ∨ q ∈ values := by
  induction values with
  | nil => simp [Static.insert]
  | cons head tail ih =>
    by_cases same : value = head
    · subst head
      simp [Static.insert]
    · by_cases less : value < head
      · simp [Static.insert, same, less, or_assoc]
      · simp [Static.insert, same, less, ih, or_assoc, or_left_comm, or_comm]

@[simp] theorem mem_ordered (q : Nat) (values : List Nat) : q ∈ ordered values ↔ q ∈ values := by
  induction values with
  | nil => rfl
  | cons head tail ih => simp [ordered, ih]

@[simp] theorem mem_normalize_definitions (q : Nat) (summary : Effects) :
    q ∈ (normalize summary).definitions ↔ q ∈ summary.definitions := by
  exact mem_ordered q summary.definitions

@[simp] theorem mem_normalize_uses (q : Nat) (summary : Effects) :
    q ∈ (normalize summary).uses ↔ q ∈ summary.uses := by
  exact mem_ordered q summary.uses

theorem register_write_frame (state : Arm64.State) (destination : Arm64.Reg)
    (value : Addr) (stack : Bool) (q : Fin 31) (different : q.val ≠ destination.toNat) :
    (state.writeX destination value stack).x q = state.x q := by
  by_cases valid : destination.toNat < 31
  · simp [Arm64.State.writeX, valid, different]
  · cases stack <;> simp [Arm64.State.writeX, valid]

theorem register_write_same (state : Arm64.State) (destination : Arm64.Reg)
    (value : Addr) (stack : Bool) (valid : destination.toNat < 31) :
    (state.writeX destination value stack).readX destination = value := by
  simp [Arm64.State.writeX, Arm64.State.readX, valid]

private theorem output_different (q : Fin 31) (uses : List Nat) (destination : Arm64.Reg)
    (flags : Bool) (summary : Effects)
    (same : some (normalize ⟨uses, Static.destination destination flags⟩) = some summary)
    (absent : q.val ∉ summary.definitions) : q.val ≠ destination.toNat := by
  intro equal
  have summaryEq := Option.some.inj same
  rw [← summaryEq] at absent
  apply absent
  simp [normalize, Static.destination, register, ← equal, q.isLt]

def NoWriteback : Arm64.Instr → Prop
  | .memory _ _ _ _ (.pre _) | .memory _ _ _ _ (.post _) => False
  | _ => True

theorem register_frame (instruction : Arm64.Instr) (summary : Effects)
    (checked : effects instruction = some summary) (supported : NoWriteback instruction)
    (state : Arm64.State) (q : Fin 31) (absent : q.val ∉ summary.definitions) :
    (Arm64.exec instruction state).x q = state.x q := by
  cases instruction with
  | addSub width subtract flags rd rn rhs =>
    have different := output_different q _ rd flags summary checked absent
    cases flags <;> simp [Arm64.execAdd, Arm64.State.write, register_write_frame, different]
  | logical width operation invert rd rn rhs =>
    have different := output_different q _ rd (operation == .ands) summary checked absent
    cases operation <;> simp [Arm64.execLogical, Arm64.State.write, register_write_frame, different]
  | moveWide width operation rd immediate amount =>
    have different := output_different q _ rd false summary checked absent
    simp [Arm64.execMoveWide, Arm64.State.write, register_write_frame, different]
  | bitfield width signed rd rn rotate top =>
    have different := output_different q _ rd false summary checked absent
    simp [Arm64.execBitfield, Arm64.State.write, register_write_frame, different]
  | bit width operation rd rn =>
    have different := output_different q _ rd false summary checked absent
    simp [Arm64.execBit, Arm64.State.write, register_write_frame, different]
  | shiftVar width operation rd rn rm =>
    have different := output_different q _ rd false summary checked absent
    change (state.write width rd _).x q = _
    exact register_write_frame state rd _ false q different
  | multiply width subtract rd rn rm ra =>
    have different := output_different q _ rd false summary checked absent
    change (state.write width rd _).x q = _
    exact register_write_frame state rd _ false q different
  | adr page rd offset =>
    have different := output_different q _ rd false summary checked absent
    change (state.writeX rd _).x q = _
    exact register_write_frame state rd _ false q different
  | select width operation rd rn rm condition =>
    have different := output_different q _ rd false summary checked absent
    change (state.write width rd _).x q = _
    exact register_write_frame state rd _ false q different
  | branch link offset =>
    cases link with
    | false => rfl
    | true =>
      have different : q.val ≠ 30 := by
        intro equal
        rw [equal] at absent
        have same := Option.some.inj checked
        rw [← same] at absent
        exact absent (by decide +kernel)
      change (state.writeX 30 _).x q = _
      apply register_write_frame
      simpa using different
  | branchCond condition offset => rfl
  | compareBranch width nonzero register offset => rfl
  | testBranch nonzero register bit offset => rfl
  | branchReg register returned => rfl
  | memory load size rt rn address =>
    cases address with
    | pre offset => contradiction
    | post offset => contradiction
    | offset offset =>
      cases load with
      | false => rfl
      | true =>
        have different : q.val ≠ rt.toNat := by
          have same := Option.some.inj checked
          rw [← same] at absent
          intro equal
          apply absent
          simp [normalize, destination, register, ← equal, q.isLt]
        cases size <;> simp [Arm64.execMemory, Arm64.address, Arm64.writeback,
          register_write_frame, different, Arm64.State.writeV]
    | reg rm extend amount =>
      cases load with
      | false => rfl
      | true =>
        have different : q.val ≠ rt.toNat := by
          have same := Option.some.inj checked
          rw [← same] at absent
          intro equal
          apply absent
          simp [normalize, destination, register, ← equal, q.isLt]
        cases size <;> simp [Arm64.execMemory, Arm64.address, Arm64.writeback,
          register_write_frame, different, Arm64.State.writeV]
  | _ => simp [effects] at checked

#print axioms register_frame
end SPromote.SummarySound
