import SShape.Split.Control.ReadDomain
import SShape.Split.Control.Locations

/-! [inferred] Prefix history is evidence about the fixed source trace only.
It supplies the prior-layer provenance theorem wherever this row needs a read.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — no target conclusion is a history premise.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

structure History (run : Run) (instructions : List Instr) (state : FragmentV1Machine.State) where
  head : List Instr
  split : run.instructions = head++instructions
  atState : state = Word.execute head (Reference.state run.a run.target)

 def initial_history (run : Run) : History run run.instructions (Reference.state run.a run.target) :=
  ⟨[],rfl,rfl⟩

 def History.next {run instruction rest state} (history : History run (instruction::rest) state) :
    History run rest (Word.exec instruction state) := {
  head := history.head++[instruction]
  split := by simpa only [List.append_assoc,List.singleton_append] using history.split
  atState := by rw [Word.execute_append]; simp only [Word.execute,←history.atState] }

 theorem History.returned {run instructions state} (history : History run instructions state) :
    (Word.execute instructions state).machine.pc = run.target.entry.machine.x 30 := by
  rw [history.atState,←Word.execute_append,←history.split]
  exact run.returned.trans (source_host run)

 theorem history_witness (run : Run) (instruction : Instr) (rest : List Instr) (state : FragmentV1Machine.State)
    (history : History run (instruction::rest) state) :
    ∃ old : STune.Run, old.a = run.a ∧ Nonempty (TunedWitness old instruction state) := by
  obtain ⟨old,input,target,instructions⟩ := tuned_run run
  have split : old.tuned = history.head++instruction::rest := instructions.trans history.split
  have witness := tuned_prefix_witness old history.head rest instruction split
  rw [target,←history.atState] at witness
  exact ⟨old,input,witness⟩

 theorem history_read_domain (run : Run) (rest : List Instr) (state : FragmentV1Machine.State)
    (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (history : History run (.memory true size rt rn mode::rest) state) (ordinary : rt.toNat ≠ 30) :
    ∀ byte, byte < size.bytes → readByte run.a ((Arm64.address state.machine rn mode).1+BitVec.ofNat 64 byte) := by
  obtain ⟨old,input,⟨witness⟩⟩ := history_witness run _ rest state history
  rw [←input]
  exact witness_read_domain old state size rt rn mode witness ordinary

 theorem history_store_outside (run : Run) (rest : List Instr) (state : FragmentV1Machine.State)
    (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (history : History run (.memory false size rt rn mode::rest) state) (ordinary : rt.toNat ≠ 30) :
    SPromote.Scope.Outside run.a.frames SPromote.Context.links (Arm64.address state.machine rn mode).1 size.bytes := by
  obtain ⟨old,input,⟨witness⟩⟩ := history_witness run _ rest state history
  rw [←input]
  exact witness_store_outside old state size rt rn mode witness ordinary

end SShape.Split.Control
