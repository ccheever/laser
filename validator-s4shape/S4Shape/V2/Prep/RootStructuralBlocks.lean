import S4Shape.V2.Prep.RootEmitCallCoverage

-- @ref LLP 0002.003#118-s4-the-route — cover scalar and call-free attribute blocks with their existing S3 execution/resource certificates.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit RootSplit.Structural
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 32768
set_option linter.unusedSimpArgs false

theorem root_pure_covered (a : EntryInput) (stmt : Stmt) (c : Config) (readonly : List Name)
    (live : LiveFrame LaserFragment.fn_935 c)
    (subset : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames, name ∈ readonly)
    (inputs : Inputs c env)
    (run : Hoare.Symbolic.exec LaserFragment.fn_935.locals readonly Hoare.Symbolic.noLengths env stmt = .ok (env',none)) :
    ∃ t, Hoare.Checked lexerS3 a stmt c .normal [] t ∧ LiveFrame LaserFragment.fn_935 t ∧
      Effect LaserFragment.fn_935 c t (fun _ => False) ∧ Hoare.Symbolic.Agrees t.frame t.state env' ∧
      Keeps readonly c t ∧ RootCoveredPath a entry {c with todo := .stmt stmt :: c.todo} t := by
  obtain ⟨t,checked,live',effect,agree,keeps,epoch⟩ := root_pure_no_allocation a stmt c readonly live subset inputs run
  have path : Path a {c with todo := .stmt stmt :: c.todo} t :=
    ⟨checked.count,checked.segment.path,checked.safe,checked.immutable,effect.weaken (fun _ h => False.elim h)⟩
  exact ⟨t,checked,live',effect,agree,keeps,root_covered_of_no_allocation path epoch⟩

theorem root_attributes_no_calls : FlowTasks (fun _ => false) ([.stmt attributes] ++ rootLocalSentinel) := by
  unfold FlowTasks
  repeat' constructor
  all_goals decide +kernel

theorem root_attributes_covered (pre : RootPre a entry) (c : Config) (s : LexState)
    (source : RootSourceAt entry {c with todo := .stmt attributes :: c.todo})
    (current : Current a c s count) (cap : count ≤ 5793) :
    ∃ t, Hoare.Checked lexerS3 a attributes c .normal [] t ∧ Effect LaserFragment.fn_935 c t (AttrWrites a) ∧
      Keeps keep c t ∧ RootCoveredPath a entry {c with todo := .stmt attributes :: c.todo} t := by
  let isolated := {c with todo := []}
  obtain ⟨last,checked,effect,keeps⟩ := attributes_checked a isolated s count cap
    (Split.live_todo current.2.1 _) current.1 (by
      intro nv member
      rcases List.mem_append.mp member with member | member
      · exact current.2.2.2.2.1 nv (List.mem_append_left _ member)
      · have same := List.mem_singleton.mp member
        subst nv
        exact current.2.2.2.2.1 _ (by simp))
  have callers : c.callers = [] := current.2.2.1
  have initialEq : outerSuffix c.todo isolated = c := by
    cases c
    simp_all [isolated,outerSuffix,outerCallers]
  have actualChecked := root_checked_outerSuffix (suffix := c.todo) checked
  rw [initialEq] at actualChecked
  have actualEffect := root_effect_outerSuffix (suffix := c.todo) effect
  rw [initialEq] at actualEffect
  have covered := root_callfree_checked_covered pre source callers root_attributes_no_calls checked
    (effect.weaken (fun _ wrote => attr_writes_root current.1 wrote))
  exact ⟨outerSuffix c.todo last,actualChecked,actualEffect,keeps,covered⟩

theorem root_covered_seq {left right : Stmt} (live : LiveFrame LaserFragment.fn_935 c)
    (first : RootCoveredPath a entry {c with todo := .stmt left :: .stmt right :: c.todo} middle)
    (todo : middle.todo = .stmt right :: c.todo)
    (second : RootCoveredPath a entry {middle with todo := .stmt right :: c.todo} t) :
    RootCoveredPath a entry {c with todo := .stmt (.seq left right) :: c.todo} t := by
  have unroll := root_covered_todo_step (a := a) (entry := entry) (Split.live_todo live _)
    (Validator.Showcase.FragmentV1.step_seq lexerS3 c left right)
  have second' : RootCoveredPath a entry middle t := by rwa [Split.restore_todo todo] at second
  exact unroll.trans (first.trans second')

theorem root_covered_ite_prefix {prep yes no : Stmt} {cond : Expr} {flag : Bool}
    (live : LiveFrame LaserFragment.fn_935 c)
    (prepared : RootCoveredPath a entry {c with todo := .stmt prep :: .branch cond yes no :: c.todo} middle)
    (todo : middle.todo = .branch cond yes no :: c.todo)
    (tested : evalBool middle.frame middle.state cond = .ok flag) :
    RootCoveredPath a entry {c with todo := .stmt (.ite prep cond yes no) :: c.todo}
      {middle with todo := .stmt (if flag then yes else no) :: c.todo} := by
  have first : step lexerS3 {c with todo := .stmt (.ite prep cond yes no) :: c.todo} =
      .next {c with todo := .stmt prep :: .branch cond yes no :: c.todo} := rfl
  have second : step lexerS3 middle = .next {middle with todo := .stmt (if flag then yes else no) :: c.todo} := by
    simp only [step,perform,todo,tested,Bind.bind,Except.bind,Pure.pure,Except.pure]
  exact (root_covered_todo_step (Split.live_todo live _) first).trans
    (prepared.trans (root_covered_todo_step (Split.live_after live prepared.path.effect) second))

end S4Shape.Callee
