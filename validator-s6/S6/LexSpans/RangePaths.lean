import S6.LexSpans.Parameters
import S6.ScanLine.Prefix
import S6.ScanLine.Field

/-!
[inferred] Finite source ranges capture both bounds and the previous local
before entering, restore that local on exit, and retain the real body Scope.
-- @ref LLP 0002.003.001#8-the-s6-pilot — generic paths for snapshot, rollback, attributes and closing emits.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {layouts : List Layout} {p : Surface.Program}

def restoreScope (s : Scope) (name : String) (old : Option Val) : Scope :=
  {s with context := restoreLocal s.context name old}

/-- Starts at the range driver's actual continuation, before setting j. -/
def RangePrefix (layouts : List Layout) (p : Surface.Program) (name : String)
    (cursor limit : Int) (old : Option Val) (body : List Surface.Stmt)
    (s : Scope) (t : Scope) : Prop :=
  ∀ suffix flow final, BodyPath layouts p suffix t flow final → ∀ stack,
    MachineSteps layouts p
      (beginRange (s.machine (.value .unit) stack) name .size cursor limit old body suffix)
      (final.machine (.flow flow) stack)

theorem range_control (s : Scope) (a b : Control) (stack : List Kont) :
    beginRange (s.machine a stack) name kind lo hi old body rest =
      beginRange (s.machine b stack) name kind lo hi old body rest := by
  unfold beginRange
  split
  · cases checkedInt kind lo <;> rfl
  · rfl

theorem RangePrefix.stop (finished : limit ≤ cursor) :
    RangePrefix layouts p name cursor limit old body s (restoreScope s name old) := by
  intro suffix flow final rest stack
  have no : ¬cursor < limit := by omega
  simpa only [beginRange,no,ite_false,restoreScope,Scope.machine] using rest stack

theorem RangePrefix.next (inside : cursor < limit)
    (checked : checkedInt .size cursor = .ok value)
    (bodyPath : BodyPath layouts p body (put s name value) mode middle)
    (back : mode = .normal ∨ mode = .continueLoop)
    (tail : RangePrefix layouts p name (cursor+1) limit old body middle final) :
    RangePrefix layouts p name cursor limit old body s final := by
  intro suffix out done rest stack
  have initial : beginRange (s.machine (.value .unit) stack) name .size cursor limit old body suffix =
      (put s name value).machine (.statements body)
        (.rangeBody name .size cursor limit old body suffix::stack) := by
    simp only [beginRange,inside,ite_true,checked,put,Scope.machine]
  rw [initial]
  apply path_trans (bodyPath _)
  rcases back with rfl | rfl
  · exact MachineSteps.next (range_control middle (.flow .normal) (.value .unit) stack) (tail suffix out done rest stack)
  · exact MachineSteps.next (range_control middle (.flow .continueLoop) (.value .unit) stack) (tail suffix out done rest stack)

theorem Prefix.forRange (lo : ExprPath layouts p first s (Val.nat .size begin) s)
    (hi : ExprPath layouts p last s (Val.nat .size finish) s)
    (beginSmall : begin < 2^64) (finishSmall : finish < 2^64)
    (range : RangePrefix layouts p name begin finish
      ((s.context.locals.find? (·.1 == name)).map Prod.snd) body s final) :
    ScanLine.Prefix layouts p [.forRange name first last body] s .normal final := by
  intro suffix out done rest stack
  refine .next rfl (path_trans (lo (.rangeLo name last body suffix::stack)) ?_)
  refine .next rfl (path_trans (hi (.rangeHi name (Val.nat .size begin) body suffix::stack)) ?_)
  have initial : machineStep layouts p (s.machine (.value (Val.nat .size finish))
      (.rangeHi name (Val.nat .size begin) body suffix::stack)) =
      beginRange (s.machine (.value .unit) stack) name .size begin finish
        ((s.context.locals.find? (·.1 == name)).map Prod.snd) body suffix := by
    simp only [machineStep,Scope.machine,Id.run,size_asInt begin beginSmall,size_asInt finish finishSmall]
    rfl
  exact .next initial (range suffix out done rest stack)

theorem restore_scope_effect : S6.ScanLine.LocalEffect [name] s (restoreScope s name old) := by
  cases old with
  | none =>
    refine ⟨rfl,rfl,rfl,rfl,fun _ _ => rfl,?_⟩
    intro other absent
    have different : other ≠ name := by simpa using absent
    simp only [restoreScope,restoreLocal,Surface.Context.read,find_filter_other _ different]
  | some value =>
    exact S6.ScanLine.LocalEffect.put (by simp)

#print axioms RangePrefix.next
#print axioms Prefix.forRange
end S6.LexSpans
