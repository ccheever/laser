import SShape.Split.Memory.Machine

-- @ref LLP 0002.003#34-producers — compose actual register and byte/ghost framing for pure regions.
namespace SShape.Split.Memory.RegionFrame
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def eligible (word : Instr) : Bool := PureCases.eligible word || match word with
  | .memory true _ _ _ (.offset _) | .memory true _ _ _ (.reg ..) => true
  | _ => false

def check (clobbers : List Nat) (word : Instr) : Bool :=
  eligible word && match SPromote.Static.effects word with
  | none => false
  | some summary => Checker.subset summary.definitions clobbers

theorem no_writeback (word : Instr) (allowed : eligible word = true) :
    SPromote.SummarySound.NoWriteback word := by
  cases word <;> try trivial
  case memory load size rt rn mode =>
    cases load <;> cases mode <;> simp_all [eligible,PureCases.eligible,SPromote.SummarySound.NoWriteback]

theorem no_stores (word : Instr) (allowed : eligible word = true) (state : Arm64.State) :
    Arm64.Conformance.stores word state = [] := by
  cases word <;> try rfl
  all_goals first
    | (simp_all [eligible,PureCases.eligible])
    | skip
  case memory load size rt rn mode =>
    cases load <;> simp_all [eligible,PureCases.eligible,Arm64.Conformance.stores]

theorem register (clobbers : List Nat) (word : Instr) (checked : check clobbers word = true)
    (state : Arm64.State) (r : Fin 31) (outside : r.val ∉ clobbers) :
    (Arm64.exec word state).x r = state.x r := by
  unfold check at checked
  simp only [Bool.and_eq_true] at checked
  cases raw : SPromote.Static.effects word with
  | none => simp only [raw,Bool.false_eq_true] at checked; exact False.elim checked.2
  | some summary =>
    rw [raw] at checked
    apply SPromote.SummarySound.register_frame word summary raw (no_writeback word checked.1) state r
    intro member
    exact outside (by simpa only [List.contains_iff_mem] using List.all_eq_true.mp checked.2 r.val member)

theorem registers (clobbers : List Nat) (words : List Instr) (checked : words.all (check clobbers) = true)
    (state : FragmentV1Machine.State) (r : Fin 31) (outside : r.val ∉ clobbers) :
    (Word.execute words state).machine.x r = state.machine.x r := by
  induction words generalizing state with
  | nil => rfl
  | cons word rest ih =>
    simp only [List.all_cons,Bool.and_eq_true] at checked
    exact (ih checked.2 (Word.exec word state)).trans (register clobbers word checked.1 state.machine r outside)

theorem memory (clobbers : List Nat) (words : List Instr) (checked : words.all (check clobbers) = true)
    (state : FragmentV1Machine.State) (address : Addr) :
    (Word.execute words state).machine.mem address = state.machine.mem address ∧
      (Word.execute words state).initialized address = state.initialized address := by
  induction words generalizing state with
  | nil => exact ⟨rfl,rfl⟩
  | cons word rest ih =>
    simp only [List.all_cons,Bool.and_eq_true] at checked
    have one := checked.1
    unfold check at one
    simp only [Bool.and_eq_true] at one
    have one := one.1
    have frame := SPromote.MemoryFrame.no_stores (fun _ => True) word state (no_stores word one state.machine) address trivial
    have tail := ih checked.2 (Word.exec word state)
    exact ⟨tail.1.trans frame.1,tail.2.trans frame.2⟩

end SShape.Split.Memory.RegionFrame
