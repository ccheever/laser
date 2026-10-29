import SShape.Split.Safety.PureFrames
import SShape.Split.Safety.Regions

/-!
[inferred] A pure macro supplies a literal located source prefix and its
actual target execution. The trace induction will extract that prefix from
the arbitrary source Run before composing safety of the remaining suffix.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — keep local CFG interpretation separate from universal path composition.
-/
namespace SShape.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def MacroSound (first last : Nat) : Prop :=
  ∀ run : Run, ∀ source target : FragmentV1Machine.State, Related run first source target →
    ∃ oldCode newCode : List Instr, oldCode ≠ [] ∧
      Word.Located STune.tunedImage oldCode source ∧ project oldCode source = newCode ∧
      Word.Safe newCode target ∧ Related run last (Word.execute oldCode source) (Word.execute newCode target)

theorem macro_values (run : Run) (first last destination : Nat) (left right : List Instr)
    (source target : FragmentV1Machine.State) (related : Related run first source target)
    (deadFlags : 32 ∉ Local.live last)
    (carry : ∀ q ∈ Local.live last, q ≠ destination → q ∈ Local.live first)
    (value : ∀ h : destination < 31,
      (Word.execute left source).machine.x ⟨destination,h⟩ = (Word.execute right target).machine.x ⟨destination,h⟩)
    (frames : ∀ q : Fin 31, q.val ∈ Local.live last → q.val ≠ destination →
      (Word.execute left source).machine.x q = source.machine.x q ∧
      (Word.execute right target).machine.x q = target.machine.x q) :
    EqualLive (Local.live last) (Word.execute left source).machine (Word.execute right target).machine := by
  constructor
  · intro q member
    by_cases hit : q.val = destination
    · subst destination
      exact value q.isLt
    · have frame := frames q member hit
      rw [frame.1,frame.2]
      exact related.values.1 q (carry q.val member hit)
  · intro member
    exact False.elim (deadFlags member)

theorem macro_assemble (run : Run) (first last : Nat) (source target : FragmentV1Machine.State)
    (related : Related run first source target) (steps : List RegionStep) (code : List Instr)
    (nonempty : stepCode steps ≠ []) (checked : stepsCheck steps = true)
    (positions : AtSteps run.a.imageBase steps source)
    (emitted : steps.flatMap (fun item => Certificate.emitted item.index) = code)
    (leftQuiet : (stepCode steps).all quiet = true) (rightQuiet : code.all quiet = true)
    (values : EqualLive (Local.live last) (Word.execute (stepCode steps) source).machine (Word.execute code target).machine)
    (sourcePC : (Word.execute (stepCode steps) source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*last))
    (targetPC : (Word.execute code target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point last)) :
    ∃ oldCode newCode : List Instr, oldCode ≠ [] ∧ Word.Located STune.tunedImage oldCode source ∧
      project oldCode source = newCode ∧ Word.Safe newCode target ∧
      Related run last (Word.execute oldCode source) (Word.execute newCode target) := by
  have base : source.entry.input.imageBase = run.a.imageBase := by rw [related.heap.sourceEntry]; rfl
  refine ⟨stepCode steps,code,nonempty,steps_located run.a.imageBase steps source base checked positions,?_,
    quiet_safe code target rightQuiet,heap_quiet run source target _ _ related.heap leftQuiet rightQuiet,values,sourcePC,targetPC⟩
  rw [steps_project run.a.imageBase steps source base checked positions,emitted]

end SShape.Split.Safety
