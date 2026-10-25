import Validator.Lower.FragmentV1.Simulation.Frames.ExplicitReturn.Metadata
import Validator.Lower.FragmentV1.Simulation.Expressions.ControlPost

/-!
[inferred] Execute the actual resolved return branch. It changes only PC,
preserving the callee relation and all canonical result bytes.
-- @ref LLP 0002.003#34-producers — reach the located egress with a real encoded segment.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.Explicit
open Showcase.FragmentV1 Certificate Recipe
open Simulation.Expressions
set_option backward.isDefEq.respectTransparency false

theorem encoded_return_branch (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (code all : Labels) (start finish targetByte : Nat) (target : Label)
    (slice : ActionSliceAt image code all (emit (.branch false target)) start finish)
    (found : code[target]? = some targetByte)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 targetByte ∧
      t.machine.mem = s.machine.mem ∧ t.initialized = s.initialized := by
  let offset := BitVec.ofInt 64 (Int.ofNat targetByte - Int.ofNat start)
  let instruction := Arm64.Instr.branch false offset
  have resolve : resolveItem code all start (.branch false target) = .ok (some instruction) := by
    simp [resolveItem, relativeLabel, labelOffset, requireSome, found, instruction, offset, bind, Except.bind, pure, Except.pure]
  obtain ⟨_, aligned, _, instructions⟩ := ActionSliceAt.emit_instruction image code all _ instruction start finish resolve slice
  have snapshot : s.entry.input = a := by obtain ⟨ghost, related⟩ := data; exact related.snapshot.1
  have located := located_single image a s start instruction instructions aligned snapshot pc
  let t := Word.execute [instruction] s
  have init : t.initialized = s.initialized := by
    apply execute_initialized_of_noStores
    intro i hi state
    have eq := List.mem_singleton.mp hi
    subst i
    rfl
  refine ⟨t, ⟨[instruction], rfl, located, ?_⟩, ?_, ?_, rfl, init⟩
  · exact Word.safe_of_no_access _ _ (by intro i hi state; have eq := List.mem_singleton.mp hi; subst i; rfl)
  · apply Simulation.Expressions.dataRel_readOnly p image a ir s t static.allocation data rfl init (Word.execute_entry _ _) rfl rfl
    intro r h0 h1 h16 h17
    rfl
  · change s.machine.pc + offset = a.imageBase + BitVec.ofNat 64 targetByte
    rw [pc]
    exact jump_address a.imageBase start targetByte

/-- The successful nested form never observes the callee's pending task tail. -/
theorem returnValues_restore_todo (ir next : Config) (values : List Value) (tail : List Task)
    (returned : returnValues {ir with todo := tail} values = .ok (.next next)) :
    returnValues ir values = .ok (.next next) := by
  obtain ⟨caller, rest, callers, _⟩ := returnValues_next {ir with todo := tail} next values returned
  have callers : ir.callers = caller :: rest := callers
  have same : returnValues ir values = returnValues {ir with todo := tail} values := by
    simp only [returnValues, callers]
  exact same.trans returned

#print axioms encoded_return_branch
#print axioms returnValues_restore_todo
end Validator.Lower.FragmentV1.Simulation.Frames.Explicit
