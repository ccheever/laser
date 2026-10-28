import SPromote.PureSound
import SPromote.WordView

/-!
[inferred] Unchanged ALU instructions preserve every location outside their
checked write set. This includes registers occupied by promoted values, not
merely the original instruction's physical operands.
-- @ref LLP 0002.003#118-s4-the-route — lift actual scalar read/write laws to arbitrary live placement.
-/
namespace SPromote.ScalarFrame
open Validator Showcase.FragmentV1 Lower.FragmentV1 Static Placement
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem pure_memory (instruction : Arm64.Instr) (state : Arm64.State)
    (eligible : PureSound.supported instruction = true) :
    (Arm64.exec instruction state).mem = state.mem := by
  funext address
  apply Arm64.Conformance.exec_frame
  intro addressBase bytes member
  cases instruction <;> simp_all [PureSound.supported,Arm64.Conformance.stores]

private theorem write_flags (state : Arm64.State) (r : Arm64.Reg) (value : Addr) (stack : Bool) :
    (state.writeX r value stack).flags = state.flags := by
  unfold Arm64.State.writeX
  split <;> first | rfl | (split <;> rfl)

attribute [local simp] write_flags

theorem flags_frame (instruction : Arm64.Instr) (summary : Effects)
    (checked : effects instruction = some summary)
    (eligible : PureSound.supported instruction = true) (state : Arm64.State)
    (absent : 32 ∉ summary.definitions) : (Arm64.exec instruction state).flags = state.flags := by
  cases instruction with
  | addSub width subtract flags rd rn rhs =>
    cases flags with
    | false => simp [Arm64.execAdd,Arm64.State.write]
    | true =>
      have same := Option.some.inj checked
      rw [←same] at absent
      exact False.elim (absent (by simp [destination]))
  | logical width operation invert rd rn rhs =>
    cases operation with
    | and => simp [Arm64.execLogical,Arm64.State.write]
    | orr => simp [Arm64.execLogical,Arm64.State.write]
    | eor => simp [Arm64.execLogical,Arm64.State.write]
    | ands =>
      have same := Option.some.inj checked
      rw [←same] at absent
      exact False.elim (absent (by simp [destination]))
  | moveWide width operation rd immediate amount =>
    simp [Arm64.execMoveWide,Arm64.State.write]
  | bitfield width signed rd rn rotate top =>
    simp [Arm64.execBitfield,Arm64.State.write]
  | bit width operation rd rn => simp [Arm64.execBit,Arm64.State.write]
  | shiftVar width operation rd rn rm =>
    change (state.write width rd _).flags = _
    simp [Arm64.State.write]
  | multiply width subtract rd rn rm ra =>
    change (state.write width rd _).flags = _
    simp [Arm64.State.write]
  | select width operation rd rn rm condition =>
    change (state.write width rd _).flags = _
    simp [Arm64.State.write]
  | _ => simp [PureSound.supported] at eligible

theorem view_frame (words : Nat) (base : Addr) (instruction : Arm64.Instr) (summary : Effects)
    (checked : effects instruction = some summary)
    (eligible : PureSound.supported instruction = true) (state : Arm64.State)
    (location : Nat) (absent : location ∉ summary.definitions) :
    WordView.view words base (Arm64.exec instruction state) location = WordView.view words base state location := by
  by_cases physical : location < 31
  · simp only [WordView.view,physical,↓reduceDIte]
    apply SummarySound.register_frame instruction summary checked _ state ⟨location,physical⟩ absent
    cases instruction <;> simp_all [PureSound.supported,SummarySound.NoWriteback]
  · by_cases flags : location = 32
    · subst location
      simp only [WordView.flags,flags_frame instruction summary checked eligible state absent]
    · simp only [WordView.view,physical,↓reduceDIte,flags,↓reduceIte]
      split
      · rw [pure_memory instruction state eligible]
      · rfl

theorem write_name (instruction : Arm64.Instr) (summary : Effects)
    (checked : effects instruction = some summary) (eligible : PureSound.supported instruction = true)
    (location : Nat) (member : location ∈ summary.definitions) : location < 31 ∨ location = 32 := by
  have register_bound : ∀ r : Arm64.Reg, ∀ q ∈ register r, q < 31 := by
    intro r q member
    unfold register at member
    split at member
    · rename_i bound
      simpa only [List.mem_singleton.mp member] using bound
    · contradiction
  cases instruction <;> simp_all only [PureSound.supported, Bool.false_eq_true]
  all_goals
    have same := Option.some.inj checked
    rw [←same] at member
    simp only [SummarySound.mem_normalize_definitions, destination,List.mem_append] at member
    first
      | (rcases member with member | member
         · exact Or.inl (register_bound _ _ member)
         · split at member <;> simp_all)
      | exact Or.inl (register_bound _ _ member)

theorem output_equal (words : Nat) (base : Addr) (instruction : Arm64.Instr) (summary : Effects)
    (checked : effects instruction = some summary) (eligible : PureSound.supported instruction = true)
    (source target : Arm64.State) (equal : PureSound.EqualInputs summary.uses source target)
    (stack : source.sp = target.sp) (location : Nat) (member : location ∈ summary.definitions) :
    WordView.view words base (Arm64.exec instruction source) location =
      WordView.view words base (Arm64.exec instruction target) location := by
  rcases write_name instruction summary checked eligible location member with physical | rfl
  · simp only [WordView.view,physical,↓reduceDIte]
    exact PureSound.output_congr instruction summary checked eligible source target equal stack ⟨location,physical⟩ member
  · rw [WordView.flags,WordView.flags,PureSound.flags_congr instruction summary checked eligible source target equal stack member]

theorem multiple_write {α β γ : Type} (plan : α → β) (before after definitions : List α)
    (source nextSource : Store α γ) (target nextTarget : Store β γ)
    (related : Related plan before source target)
    (carried : ∀ q ∈ after, q ∉ definitions → q ∈ before)
    (safe : ∀ d ∈ definitions, WriteSafe plan d after)
    (sourceFrame : ∀ q, q ∉ definitions → nextSource q = source q)
    (targetFrame : ∀ q, (∀ d ∈ definitions, q ≠ plan d) → nextTarget q = target q)
    (written : ∀ q ∈ after, q ∈ definitions → nextSource q = nextTarget (plan q)) :
    Related plan after nextSource nextTarget := by
  intro q member
  by_cases writes : q ∈ definitions
  · exact written q member writes
  · rw [sourceFrame q writes,targetFrame (plan q)]
    · exact related q (carried q member writes)
    · intro d destination
      exact safe d destination q member (fun same => writes (same ▸ destination))

theorem pure_related (words : Nat) (base : Addr) (plan : Nat → Nat)
    (before after : List Nat) (instruction : Arm64.Instr) (summary : Effects)
    (checked : effects instruction = some summary) (eligible : PureSound.supported instruction = true)
    (source target : Arm64.State)
    (related : Related plan before (WordView.view words base source) (WordView.view words base target))
    (fixed : ∀ d ∈ summary.definitions, plan d = d)
    (carried : ∀ q ∈ after, q ∉ summary.definitions → q ∈ before)
    (safe : ∀ d ∈ summary.definitions, WriteSafe plan d after)
    (inputs : (∃ q ∈ after, q ∈ summary.definitions) → PureSound.EqualInputs summary.uses source target)
    (stack : source.sp = target.sp) :
    Related plan after (WordView.view words base (Arm64.exec instruction source))
      (WordView.view words base (Arm64.exec instruction target)) := by
  refine multiple_write plan before after summary.definitions
    (WordView.view words base source) (WordView.view words base (Arm64.exec instruction source))
    (WordView.view words base target) (WordView.view words base (Arm64.exec instruction target))
    related carried safe ?_ ?_ ?_
  · exact view_frame words base instruction summary checked eligible source
  · intro q absent
    apply view_frame words base instruction summary checked eligible target q
    intro member
    exact absent q member (fixed q member).symm
  · intro q member writes
    rw [fixed q writes]
    exact output_equal words base instruction summary checked eligible source target
      (inputs ⟨q,member,writes⟩) stack q writes

#print axioms pure_related
end SPromote.ScalarFrame
