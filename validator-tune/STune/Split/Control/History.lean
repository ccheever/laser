import STune.Split.Control.SourceStores

/-!
[inferred] Every replayed source state is an actual prefix of the independently
closed clean witness. This supplies provenance without assuming any tune row.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain the actual clean prefix through trace induction.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] proposal bundle SClean.bundle SPromote.Context.proposal

structure History (run : Run) (instructions : List Instr) (state : FragmentV1Machine.State) where
  old : SClean.Split.Run
  input : old.a = run.a
  target : old.target = Reference.state run.a run.target
  head : List Instr
  split : old.cleaned = head++instructions
  atState : state = Word.execute head old.target

theorem initial_history (run : Run) : Nonempty (History run run.instructions (Reference.state run.a run.target)) := by
  obtain ⟨old,input,target,instructions⟩ := clean_run run
  exact ⟨old,input,target,[],instructions,by rw [Word.execute,target]⟩

def History.next {run instruction rest state} (history : History run (instruction::rest) state) :
    History run rest (Word.exec instruction state) := {
  old := history.old, input := history.input, target := history.target,
  head := history.head++[instruction]
  split := by simpa only [List.append_assoc,List.singleton_append] using history.split
  atState := by rw [Word.execute_append]; simp only [Word.execute,←history.atState] }

theorem history_read_domain (run : Run) (index : Nat) (bound : index < 6027) (rest : List Instr)
    (state : FragmentV1Machine.State) (history : History run (source index::rest) state)
    (size : Arm64.Size) (rt rn : Fin 31) (off : Addr) (scalar : size ≠ .q) (ordinary : rt.val ≠ 30)
    (actual : source index = .memory true size (Recipe.reg rt) (Recipe.reg rn) (.offset off))
    (frameBase : state.machine.x 6 = run.a.frames) :
    ∀ byte, byte < size.bytes → readByte run.a (state.machine.x rn+off+BitVec.ofNat 64 byte) := by
  have frame : state.machine.x 6 = history.old.a.frames := by rw [history.input]; exact frameBase
  have domain := source_data_domain history.old history.head rest state index bound size rt rn off scalar ordinary
    actual history.split history.atState frame
  rw [history.input] at domain
  exact domain

theorem history_store_outside (run : Run) (index : Nat) (bound : index < 6027) (rest : List Instr)
    (state : FragmentV1Machine.State) (history : History run (source index::rest) state)
    (size : Arm64.Size) (rt rn : Fin 31) (off : Addr) (scalar : size ≠ .q) (ordinary : rt.val ≠ 30)
    (actual : source index = .memory false size (Recipe.reg rt) (Recipe.reg rn) (.offset off))
    (frameBase : state.machine.x 6 = run.a.frames) :
    SPromote.Scope.Outside run.a.frames SPromote.Context.links (state.machine.x rn+off) size.bytes := by
  have frame : state.machine.x 6 = history.old.a.frames := by rw [history.input]; exact frameBase
  have outside := source_store_outside history.old history.head rest state index bound size rt rn off scalar ordinary
    actual history.split history.atState frame
  rw [history.input] at outside
  exact outside

end STune.Split.Control
