import S4Shape.V2.Prep.RootCoveredStages
import Validator.Showcase.LexerCore.RootPhysical.Front

-- @ref LLP 0002.003#118-s4-the-route — replay isolated S3 root segments under their real continuation, retaining loop exits and complete effects.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootPhysical Hoare.CoreRules
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 32768

theorem root_loopExit_error_append (failed : loopExit mode tasks = .error message) :
    loopExit mode (tasks ++ suffix) = loopExit mode suffix := by
  induction tasks with
  | nil => rfl
  | cons task tail ih =>
    cases task <;> try {exact ih failed}
    case loopNext prep cond ann body rank =>
      cases mode <;> simp only [loopExit] at failed <;> cases failed

theorem root_effect_outerSuffix {footprint : Addr → Prop} (effect : Effect fn c t footprint mutable) :
    Effect fn (outerSuffix suffix c) (outerSuffix suffix t) footprint mutable := by
  rcases effect with ⟨frame,callers,grows,fresh,bytes,init,cells,params,trace⟩
  exact ⟨frame,congrArg (outerCallers suffix) callers,grows,fresh,bytes,init,cells,params,trace⟩

theorem root_checked_outerSuffix (checked : CoreRules.Checked lexerS3 a stmt c exit_ values t) :
    CoreRules.Checked lexerS3 a stmt (outerSuffix suffix c) exit_ values (outerSuffix suffix t) := by
  have safe := safe_outerSuffix (suffix := suffix) checked.segment.path (Nat.le_refl _) checked.safe
  have safe' : AccessSafe lexerS3 a checked.count {outerSuffix suffix c with todo := .stmt stmt :: (outerSuffix suffix c).todo} := by
    simpa only [outerSuffix_cons] using safe
  refine ⟨checked.count,?_,safe',checked.immutable⟩
  cases segment : checked.segment with
  | normal path rest callers =>
    apply Segment.normal (by simpa only [outerSuffix_cons] using steps_outerSuffix (suffix := suffix) path)
    · simp only [outerSuffix,rest,callers]
    · exact congrArg (outerCallers suffix) callers
  | returned path pending callers evaluated =>
    rename_i rest es
    apply Segment.returned (by simpa only [outerSuffix_cons] using steps_outerSuffix (suffix := suffix) path)
      (es := es) (rest := if t.callers.isEmpty then rest ++ suffix else rest)
    · cases scope : t.callers <;> simp [outerSuffix,scope,pending]
    · exact congrArg (outerCallers suffix) callers
    · exact evaluated
  | breakLoop path pending callers =>
    rename_i rest
    apply Segment.breakLoop (by simpa only [outerSuffix_cons] using steps_outerSuffix (suffix := suffix) path)
      (rest := if t.callers.isEmpty then rest ++ suffix else rest)
    · cases scope : t.callers <;> simp [outerSuffix,scope,pending]
    · exact congrArg (outerCallers suffix) callers
  | continueLoop path pending callers =>
    rename_i rest
    apply Segment.continueLoop (by simpa only [outerSuffix_cons] using steps_outerSuffix (suffix := suffix) path)
      (rest := if t.callers.isEmpty then rest ++ suffix else rest)
    · cases scope : t.callers <;> simp [outerSuffix,scope,pending]
    · exact congrArg (outerCallers suffix) callers

theorem root_segmentRun_extend (callers : c.callers = [])
    (run : SegmentRun a stmt {c with todo := []} exit_ t) :
    SegmentRun a stmt c exit_ (outerSuffix c.todo t) := by
  have tCallers : t.callers = [] := run.callers.trans callers
  have initial : outerSuffix c.todo {c with todo := []} = c := by
    cases c
    simp_all [outerSuffix,outerCallers]
  have checked := root_checked_outerSuffix (suffix := c.todo) run.checked
  rw [initial] at checked
  refine ⟨checked,run.frame,?_,run.effect,?_⟩
  · simp only [outerSuffix,tCallers,outerCallers,callers]
  · intro mode
    have failed := run.stack mode
    change loopExit mode t.todo = .error "loop exit outside loop" at failed
    simpa only [outerSuffix,tCallers,List.isEmpty_nil,ite_true] using root_loopExit_error_append (suffix := c.todo) failed

#print axioms root_segmentRun_extend
end S4Shape.Callee
