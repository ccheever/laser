import SShape.Split.Control.Source

/-! [inferred] Code coordinates are injective independently of memory values.
The admitted host return lies outside every source instruction coordinate.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — identify actual source instructions and exclude premature host returns.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem source_host (run : Run) :
    (Reference.state run.a run.target).entry.machine.x 30 = run.target.entry.machine.x 30 := by
  rw [run.entry.canonical]
  rfl

 theorem host_not_index (run : Run) (index : Nat) (bound : index < 4419)
    (position : run.target.entry.machine.x 30 = run.a.imageBase+BitVec.ofNat 64 (4*index)) : False := by
  have entry := Reference.artifact run.a run.target run.entry
  have code := Word.codePC_index lexerS3 STune.tunedImage run.a STune.tuned_placement entry.aligned
    (by rw [←entry.extent]; exact entry.noWrap) index (by rw [STune.DecodeFacts.instruction_count]; exact bound)
  have initial : run.target.entry.machine.x 30 = run.target.machine.x 30 := by rw [run.entry.canonical]; rfl
  rw [←position,initial] at code
  exact entry.returnOutside code.2.1

 theorem source_current (run : Run) (source : FragmentV1Machine.State)
    (entry : source.entry = (Reference.state run.a run.target).entry)
    (index : Nat) (bound : index < 4419) (pc : source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*index))
    (instruction : Instr)
    (located : ∃ j, j < STune.tunedImage.intentions.length ∧ STune.tunedImage.intentions[j]? = some instruction ∧
      source.machine.pc = source.entry.input.imageBase+BitVec.ofNat 64 (4*j)) : instruction = Certificate.source index := by
  obtain ⟨j,within,word,position⟩ := located
  rw [STune.DecodeFacts.instruction_count] at within
  have base : source.entry.input.imageBase = run.a.imageBase := by rw [entry]; rfl
  rw [base,pc] at position
  have encoded : BitVec.ofNat 64 (4*index) = BitVec.ofNat 64 (4*j) := by bv_omega
  have numeric := congrArg BitVec.toNat encoded
  simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show 4*index < 2^64 by omega),
    Nat.mod_eq_of_lt (show 4*j < 2^64 by omega)] at numeric
  have equal : j = index := by omega
  subst j
  have lookup := Lookup.source index bound
  rw [word] at lookup
  exact lookup.symm

 theorem host_unlocated (run : Run) (source : FragmentV1Machine.State)
    (entry : source.entry = (Reference.state run.a run.target).entry)
    (pc : source.machine.pc = run.target.entry.machine.x 30) (instruction : Instr)
    (located : ∃ j, j < STune.tunedImage.intentions.length ∧ STune.tunedImage.intentions[j]? = some instruction ∧
      source.machine.pc = source.entry.input.imageBase+BitVec.ofNat 64 (4*j)) : False := by
  obtain ⟨index,bound,_word,position⟩ := located
  rw [STune.DecodeFacts.instruction_count] at bound
  have base : source.entry.input.imageBase = run.a.imageBase := by rw [entry]; rfl
  rw [base,pc] at position
  exact host_not_index run index bound position

end SShape.Split.Control
