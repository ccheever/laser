import S4Shape.V2.Prep.RootAtomicCoverage

-- @ref LLP 0002.003#118-s4-the-route — lift call-free S3 scalar/store/loop blocks under the real root continuation without re-proving their resources.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit Hoare.CoreRules
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 32768

theorem root_callfree_checked_covered {c t : Config} (pre : RootPre a entry)
    (source : RootSourceAt entry {c with todo := .stmt stmt :: c.todo}) (callers : c.callers = [])
    (certificate : FlowTasks (fun _ => false) ([.stmt stmt] ++ rootLocalSentinel))
    (checked : CoreRules.Checked lexerS3 a stmt {c with todo := []} .normal [] t)
    (effect : Effect LaserFragment.fn_935 {c with todo := []} t (rootWrites a)) :
    RootCoveredPath a entry {c with todo := .stmt stmt :: c.todo} (outerSuffix c.todo t) := by
  have frameC : c.frame = entry.frame := source.choose_spec.2
  have old : OldActivation lexerS3 c.frame entry.state.nextCell := by
    simpa only [frameC] using root_oldActivation (root_pre_ready pre)
  have bound : entry.state.nextCell ≤ c.state.nextCell := by
    have counter := steps_nextCell_mono source.choose_spec.1
    exact counter
  have entryCallers : entry.callers = [] := by
    obtain ⟨_,m,contract,started⟩ := pre
    rw [RootSplit.Init.entry_config started]
    rfl
  have initialEq : outerSuffix c.todo {c with todo := []} = c := by
    cases c
    simp_all [outerSuffix,outerCallers]
  have actualChecked := root_checked_outerSuffix (suffix := c.todo) checked
  rw [initialEq] at actualChecked
  have actualEffect := root_effect_outerSuffix (suffix := c.todo) effect
  rw [initialEq] at actualEffect
  have steps : Steps lexerS3 checked.count {c with todo := .stmt stmt :: c.todo} (outerSuffix c.todo t) := by
    simpa only [outerSuffix_cons,initialEq] using steps_outerSuffix (suffix := c.todo) checked.segment.path
  refine ⟨⟨actualChecked.count,actualChecked.segment.path,actualChecked.safe,actualChecked.immutable,actualEffect⟩,
    checked.count,steps,?_⟩
  intro current k reached before same scope
  have impossible : ∀ dst name args site rest, current.todo = .stmt (.call dst name args site) :: rest → False := by
    intro dst name args site rest pending
    let suffix := c.todo ++ entry.todo
    obtain ⟨localC,tail,path,equal,localScope,call⟩ := root_local_pending_prefix checked.segment.path (suffix := suffix)
      (by simpa only [suffix,outerSuffix,callers,outerCallers,List.isEmpty_nil,ite_true,List.cons_append,List.nil_append] using reached)
      before (scope.trans entryCallers) pending
    have accepted := root_local_call_policy (initial := {c with todo := [.stmt stmt]})
      (sentinel := rootLocalSentinel) old bound callers localScope certificate path
      (by simpa only [equal,outerSuffix] using same.trans frameC.symm) call
    cases accepted
  constructor <;> intro dst args site rest pending <;> exact False.elim (impossible _ _ _ _ _ pending)

theorem root_pending_name_eq {c : Config}
    (first : c.todo = .stmt (.call dst name args site) :: rest)
    (second : c.todo = .stmt (.call dst' name' args' site') :: rest') : name = name' := by
  exact (Stmt.call.inj (Task.stmt.inj (List.cons.inj (first.symm.trans second)).1)).2.1

theorem root_admissions_of_emit (facts : EmitSiteFacts .root a entry c (rootWrites a))
    (pending : c.todo = .stmt (.call dst "emit" args site) :: rest) : RootCallAdmissions a entry c := by
  constructor
  · intro dst' args' site' rest' call
    have names := root_pending_name_eq pending call
    simp at names
  · intro dst' args' site' rest' call
    have names := root_pending_name_eq pending call
    simp at names
  · intro dst' args' site' rest' call
    have names := root_pending_name_eq pending call
    simp at names
  · intros
    exact facts

theorem root_admissions_of_declaration (facts : SizeSiteFacts .declaration LaserFragment.fn_935 [] a entry c)
    (pending : c.todo = .stmt (.call dst "declaration" args site) :: rest) : RootCallAdmissions a entry c := by
  constructor
  · intro dst' args' site' rest' call
    have names := root_pending_name_eq pending call
    simp at names
  · intros
    exact facts
  · intro dst' args' site' rest' call
    have names := root_pending_name_eq pending call
    simp at names
  · intro dst' args' site' rest' call
    have names := root_pending_name_eq pending call
    simp at names

theorem root_callfree_lift {c : Config} {footprint : Addr → Prop} {P : Config → Prop}
    (pre : RootPre a entry) (source : RootSourceAt entry {c with todo := .stmt stmt :: c.todo}) (callers : c.callers = [])
    (certificate : FlowTasks (fun _ => false) ([.stmt stmt] ++ rootLocalSentinel))
    (sub : ∀ addr, footprint addr → rootWrites a addr)
    (stable : ∀ t todo, P t → P {t with todo := todo})
    (run : ∃ t, CoreRules.Checked lexerS3 a stmt {c with todo := []} .normal [] t ∧
      Effect LaserFragment.fn_935 {c with todo := []} t footprint ∧ P t) :
    ∃ t, CoreRules.Checked lexerS3 a stmt c .normal [] t ∧ Effect LaserFragment.fn_935 c t footprint ∧ P t ∧
      RootCoveredPath a entry {c with todo := .stmt stmt :: c.todo} t := by
  obtain ⟨last,checked,effect,post⟩ := run
  have lastCallers : last.callers = [] := by
    have scope : last.callers = c.callers := by cases checked.segment <;> assumption
    exact scope.trans callers
  have initialEq : outerSuffix c.todo {c with todo := []} = c := by
    cases c
    simp_all [outerSuffix,outerCallers]
  have actualChecked := root_checked_outerSuffix (suffix := c.todo) checked
  rw [initialEq] at actualChecked
  have actualEffect := root_effect_outerSuffix (suffix := c.todo) effect
  rw [initialEq] at actualEffect
  refine ⟨outerSuffix c.todo last,actualChecked,actualEffect,?_,
    root_callfree_checked_covered pre source callers certificate checked (effect.weaken sub)⟩
  simpa only [outerSuffix,lastCallers,outerCallers,List.isEmpty_nil,ite_true] using stable last (last.todo ++ c.todo) post

theorem root_covered_todo_step (live : LiveFrame LaserFragment.fn_935 c)
    (next : step lexerS3 c = .next {c with todo := todo}) : RootCoveredPath a entry c {c with todo := todo} :=
  root_covered_of_no_allocation (Split.Path.todoStep a live next) rfl

#print axioms root_callfree_checked_covered
end S4Shape.Callee
