import SShape.Split.Control.History
import SShape.Split.Control.Locations

/-! [inferred] A whole pure CFG emits at its entry. Its remaining source
instructions form a located, non-emitting queue, with the boundary relation
already established at that queue's end. Induction still consumes the actual
source list one instruction at a time.
-- @ref LLP 0002.003#34-producers — compose variable-width actual trace steps without guessing a source path.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def Deferred (ready : FragmentV1Machine.State → FragmentV1Machine.State → Prop)
    (source target : FragmentV1Machine.State) : Prop :=
  ∃ todo : List Instr, Word.Located STune.tunedImage todo source ∧
    project todo source = [] ∧ ready (Word.execute todo source) target

 theorem defer_ready (ready : FragmentV1Machine.State → FragmentV1Machine.State → Prop)
    (source target : FragmentV1Machine.State) (related : ready source target) : Deferred ready source target :=
  ⟨[],trivial,rfl,related⟩

 theorem trace_of_deferred (run : Run)
    (ready : FragmentV1Machine.State → FragmentV1Machine.State → Prop)
    (entry : ∀ source target, ready source target → source.entry = (Reference.state run.a run.target).entry)
    (finish : ∀ source target, ready source target → source.machine.pc = run.target.entry.machine.x 30 →
      target.machine.pc = run.target.entry.machine.x 30)
    (progress : ∀ instruction rest source target, ready source target → History run (instruction::rest) source →
      Word.Located STune.tunedImage (instruction::rest) source → Word.Safe (instruction::rest) source →
      Word.Located shapedImage (Certificate.emitted (sourceIndex source)) target ∧
      Deferred ready (Word.exec instruction source) (Word.execute (Certificate.emitted (sourceIndex source)) target))
    (instructions : List Instr) (source target : FragmentV1Machine.State)
    (history : History run instructions source) (related : Deferred ready source target)
    (located : Word.Located STune.tunedImage instructions source) (safe : Word.Safe instructions source)
    (returned : (Word.execute instructions source).machine.pc = run.target.entry.machine.x 30) :
    Word.Located shapedImage (project instructions source) target ∧
      (Word.execute (project instructions source) target).machine.pc = run.target.entry.machine.x 30 := by
  induction instructions generalizing source target with
  | nil =>
    obtain ⟨todo,todoLocated,_silent,atEnd⟩ := related
    cases todo with
    | nil => exact ⟨trivial,finish source target atEnd returned⟩
    | cons instruction tail =>
      have sourceEntry : source.entry = (Reference.state run.a run.target).entry := by
        have known := entry _ target atEnd
        simpa only [Word.execute_entry] using known
      exact False.elim (host_unlocated run source sourceEntry returned instruction todoLocated.1)
  | cons instruction rest ih =>
    obtain ⟨todo,todoLocated,silent,atEnd⟩ := related
    cases todo with
    | nil =>
      have result := progress instruction rest source target atEnd history located safe
      have tail := ih (Word.exec instruction source) (Word.execute (Certificate.emitted (sourceIndex source)) target)
        history.next result.2 located.2 safe.2 returned
      rw [project]
      exact ⟨(Word.located_append shapedImage _ _ target).mpr ⟨result.1,tail.1⟩,
        by rw [Word.execute_append]; exact tail.2⟩
    | cons next pending =>
      have same := SPromote.LinearUpgrade.instruction_unique STune.tunedImage source instruction next
        (by rw [STune.DecodeFacts.instruction_count]; decide) located.1 todoLocated.1
      subst next
      change Certificate.emitted (sourceIndex source) ++ project pending (Word.exec instruction source) = [] at silent
      have parts := List.append_eq_nil_iff.mp silent
      have following : Deferred ready (Word.exec instruction source) target :=
        ⟨pending,todoLocated.2,parts.2,atEnd⟩
      have tail := ih (Word.exec instruction source) target history.next following located.2 safe.2 returned
      simpa only [project,parts.1,List.nil_append] using tail

end SShape.Split.Control
