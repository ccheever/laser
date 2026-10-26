import S4Shape.V2.Prep.ScanFragmentCoverage

-- @ref LLP 0002.003#118-s4-the-route — lift existing S3 checked fragments to their actual caller continuation with call coverage, preserving the original state and effects.
namespace S4Shape.Callee.ScanCoverage
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules Scan ScanSplit
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
variable {c t : Config} {start finish : Nat} {accept : Config → Prop}

 theorem suffix_todo (same : t.frame = c.frame) (scope : t.callers = c.callers)
    (exclude : ∀ saved ∈ c.callers, saved.frame ≠ c.frame) :
    activationSuffix c.frame suffix t = {t with todo := t.todo ++ suffix} := by
  classical
  have callers : (activationSuffix c.frame suffix t).callers = t.callers :=
    suffix_callers (by simpa only [scope] using exclude)
  simp only [activationSuffix,same,ite_true] at callers ⊢
  rw [callers]

 theorem checked_suffix (live : LiveFrame LaserFragment.fn_934 c)
    (raw : CoreRules.Checked lexerS3 a stmt {c with todo := []} exit values t)
    (same : t.frame = c.frame) :
    CoreRules.Checked lexerS3 a stmt c exit values {t with todo := t.todo ++ c.todo} := by
  classical
  have old := live_old live
  have nonvoid : c.frame.results ≠ [] := by rw [live.results]; decide
  have scope : t.callers = c.callers := by cases raw.segment <;> assumption
  have lifted := steps_suffix (c := {c with todo := [.stmt stmt]}) (suffix := c.todo) old
    (Nat.le_refl _) nonvoid raw.segment.path
  have startEq : activationSuffix c.frame c.todo {c with todo := [.stmt stmt]} =
      {c with todo := .stmt stmt :: c.todo} := by
    simpa only [activationSuffix_cons] using congrArg (fun base => {base with todo := .stmt stmt :: base.todo})
      (suffix_self (suffix := c.todo) (live_exclude live))
  have endEq := suffix_todo (suffix := c.todo) same scope (live_exclude live)
  rw [startEq,endEq] at lifted
  have safe := safe_suffix (c := {c with todo := [.stmt stmt]}) (suffix := c.todo) old
    (Nat.le_refl _) nonvoid raw.segment.path raw.safe
  rw [startEq] at safe
  refine ⟨raw.count,?_,safe,raw.immutable⟩
  cases raw.segment with
  | normal steps rest callers => exact .normal lifted (by simp only [rest,List.nil_append]) callers
  | returned steps pending callers evaluated =>
    exact .returned lifted (by rw [pending]; rfl) callers evaluated
  | breakLoop steps pending callers => exact .breakLoop lifted (by rw [pending]; rfl) callers
  | continueLoop steps pending callers => exact .continueLoop lifted (by rw [pending]; rfl) callers

 theorem initial_not_relevant (calls : flowCalls notRelevant stmt = true) :
    ¬ Relevant {c with todo := .stmt stmt :: rest} := by
  rintro ⟨dst,name,args,site,tail,pending,member⟩
  have same := Task.stmt.inj (List.cons.inj pending).1
  rw [same] at calls
  have absent : name ∉ ["vendor_end","ident_end","number_overflows","template_end","emit"] := by
    simpa [flowCalls,notRelevant,List.contains_eq_mem] using calls
  exact absent member

 theorem checked_no_relevant_path (live : LiveFrame LaserFragment.fn_934 c)
    (ordinary : ∀ point, ¬ Relevant point → accept point)
    (calls : flowCalls notRelevant stmt = true) (scopeValid : prepStmtScoped 1 stmt = true)
    (raw : CoreRules.Checked lexerS3 a stmt {c with todo := []} exit values t)
    (effect : Effect LaserFragment.fn_934 c t (scanWrites a initial start finish) scanMutable) :
    Path accept a initial start finish {c with todo := .stmt stmt :: c.todo} {t with todo := t.todo ++ c.todo} := by
  have old := live_old live
  have nonvoid : c.frame.results ≠ [] := by rw [live.results]; decide
  have lifted := steps_suffix (c := {c with todo := [.stmt stmt]}) (suffix := c.todo) old
    (Nat.le_refl _) nonvoid raw.segment.path
  have startEq : activationSuffix c.frame c.todo {c with todo := [.stmt stmt]} =
      {c with todo := .stmt stmt :: c.todo} := by
    simpa only [activationSuffix_cons] using congrArg (fun base => {base with todo := .stmt stmt :: base.todo})
      (suffix_self (suffix := c.todo) (live_exclude live))
  have endEq := suffix_todo (suffix := c.todo) effect.1 effect.2.1 (live_exclude live)
  rw [startEq,endEq] at lifted
  have safe := safe_suffix (c := {c with todo := [.stmt stmt]}) (suffix := c.todo) old
    (Nat.le_refl _) nonvoid raw.segment.path raw.safe
  rw [startEq] at safe
  refine ⟨raw.count,lifted,safe,raw.immutable,effect,?_⟩
  apply fragment_covers_suffix live ordinary raw.segment.path
  · intro k earlier point prefix_ same
    exact Or.inr (fragment_no_relevant live calls scopeValid raw.segment.path earlier prefix_ same)
  · exact ordinary _ (initial_not_relevant calls)

 theorem checked_call_path (live : LiveFrame LaserFragment.fn_934 c)
    (ordinary : ∀ point, ¬ Relevant point → accept point)
    (raw : CoreRules.Checked lexerS3 a (.call dst name args site) {c with todo := []} .normal [] t)
    (effect : Effect LaserFragment.fn_934 c t (scanWrites a initial start finish) scanMutable)
    (admitted : accept {c with todo := .stmt (.call dst name args site) :: c.todo}) :
    Path accept a initial start finish {c with todo := .stmt (.call dst name args site) :: c.todo}
      {t with todo := t.todo ++ c.todo} := by
  have old := live_old live
  have nonvoid : c.frame.results ≠ [] := by rw [live.results]; decide
  have lifted := steps_suffix (c := {c with todo := [.stmt (.call dst name args site)]})
    (suffix := c.todo) old (Nat.le_refl _) nonvoid raw.segment.path
  have startEq : activationSuffix c.frame c.todo {c with todo := [.stmt (.call dst name args site)]} =
      {c with todo := .stmt (.call dst name args site) :: c.todo} := by
    simpa only [activationSuffix_cons] using congrArg
      (fun base => {base with todo := .stmt (.call dst name args site) :: base.todo})
      (suffix_self (suffix := c.todo) (live_exclude live))
  have endEq := suffix_todo (suffix := c.todo) effect.1 effect.2.1 (live_exclude live)
  rw [startEq,endEq] at lifted
  have safe := safe_suffix (c := {c with todo := [.stmt (.call dst name args site)]}) (suffix := c.todo) old
    (Nat.le_refl _) nonvoid raw.segment.path raw.safe
  rw [startEq] at safe
  refine ⟨raw.count,lifted,safe,raw.immutable,effect,?_⟩
  apply fragment_covers_suffix live ordinary raw.segment.path
  · intro k earlier point prefix_ same
    by_cases zero : k = 0
    · exact Or.inl zero
    · exact Or.inr (fragment_call_after live raw.segment.path (by omega) prefix_ same)
  · exact admitted

#print axioms checked_suffix
#print axioms checked_no_relevant_path
#print axioms checked_call_path
end S4Shape.Callee.ScanCoverage
