import S4Shape.V2.ScanJoint.ColorChecks

-- @ref LLP 0002.003#118-s4-the-route — one cursor induction carries both real color loops and their common ordered store trace.
namespace S4Shape.V2.ScanJoint.Quoted.Color
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress (Path)
set_option maxRecDepth 32768
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem loop_head_pair (o : ScanProgress.Origin) (tailF tailV : List Task) (bound : o.finish ≤ o.af.n) :
    ∀ rank pos f v previous, o.finish-pos = rank → Facts o f v pos o.finish → pos ≤ o.finish →
      f.todo = .loopHead ScanSplit.Quoted.colorPrep ScanSplit.Quoted.colorCondition
        ScanSplit.Quoted.colorAnnotation ScanSplit.Quoted.colorBody previous :: tailF →
      v.todo = .loopHead prep condition annotation body previous :: tailV →
      (previous = none ∨ ∃ old, previous = some [old] ∧ o.finish-pos < old) →
      ∃ t u next, PairedPath o f v t u ∧ Facts o t u next o.finish ∧
        t.todo = tailF ∧ u.todo = tailV ∧ pos ≤ next ∧ next ≤ o.finish ∧
        ReadEffect keep f.frame f.state t.state ∧ ReadEffect keep v.frame v.state u.state := by
  intro rank
  induction rank using Nat.strongRecOn with
  | ind rank ih =>
    intro pos f v previous rankEq facts ordered todoF todoV decrease
    have hn : o.af.n ≤ 16777214 := facts.frozen.source.1.1.1
    have hnV : o.av.n ≤ 16777214 := by simpa only [o.same.2.2.2.2.1] using hn
    have boundV : o.finish ≤ o.av.n := by simpa only [o.same.2.2.2.2.1] using bound
    let testF := .loopTest ScanSplit.Quoted.colorPrep ScanSplit.Quoted.colorCondition
      ScanSplit.Quoted.colorAnnotation ScanSplit.Quoted.colorBody previous :: tailF
    let testV := .loopTest prep condition annotation body previous :: tailV
    let prepF := {f with todo := .stmt ScanSplit.Quoted.colorPrep :: testF}
    let prepV := {v with todo := .stmt prep :: testV}
    have checksF := ScanSplit.Quoted.color_checks (facts.frozen.todo tailF) ordered bound
    have checksV := target_checks (ScanProgress.Decimal.facts_todo facts.variant tailV) ordered boundV
    have head : PairedPath o f v prepF prepV := todo_pair o f v
      (by
        have step := step_loopHead (prep := ScanSplit.Quoted.colorPrep) (cond := ScanSplit.Quoted.colorCondition) (ann := ScanSplit.Quoted.colorAnnotation) (body := ScanSplit.Quoted.colorBody) (previous := previous) lexerS3 {f with todo := tailF} checksF.1
        rwa [Split.restore_todo todoF] at step)
      (by
        have step := step_loopHead (prep := prep) (cond := condition) (ann := annotation) (body := body) (previous := previous) shapeProgram {v with todo := tailV} checksV.1
        rwa [Split.restore_todo todoV] at step)
    obtain ⟨outF,execF,flagF,readF⟩ := frozen_prep_certificate o.af f.state.mem pos o.finish hn ordered bound
    obtain ⟨outV,execV,flagV,readV⟩ := prep_certificate o.av v.state.mem pos o.finish hnV ordered boundV
    obtain ⟨p,q,prepared,after,frameP,frameQ,effectP,effectQ,agreeP,agreeQ,todoP,todoQ⟩ :=
      read_exec_pair (facts.with_todo prepF.todo prepV.todo) rfl rfl execF execV readF readV
    have decision := admit_equal facts bound
    have truthF : evalBool p.frame p.state ScanSplit.Quoted.colorCondition = .ok (admit o.af f.state.mem pos o.finish) := by
      rw [ScanSplit.Quoted.color_condition_shape]
      change (p.frame.read p.state "$shortCircuitResult278" >>= Value.asBool) = _
      rw [agreeP _ _ flagF]
      rfl
    have truthV : evalBool q.frame q.state condition = .ok (admit o.af f.state.mem pos o.finish) := by
      rw [condition_shape]
      change (q.frame.read q.state "$shortCircuitResult278" >>= Value.asBool) = _
      rw [agreeQ _ _ flagV]
      simpa only [Bind.bind,Except.bind,Value.asBool,decision,Pure.pure,Except.pure]
    by_cases positive : admit o.af f.state.mem pos o.finish = true
    · have inside : pos < o.finish := by
        have admitted := positive
        simp only [admit,Bool.and_eq_true,decide_eq_true_eq] at admitted
        exact admitted.1
      let measure := o.finish-pos
      let nextF := .loopNext ScanSplit.Quoted.colorPrep ScanSplit.Quoted.colorCondition
        ScanSplit.Quoted.colorAnnotation ScanSplit.Quoted.colorBody [measure] :: tailF
      let nextV := .loopNext prep condition annotation body [measure] :: tailV
      let bodyF := {p with todo := .stmt ScanSplit.Quoted.colorBody :: nextF}
      let bodyV := {q with todo := .stmt body :: nextV}
      have checksP := ScanSplit.Quoted.color_checks (after.frozen.todo tailF) ordered bound
      have checksQ := target_checks (ScanProgress.Decimal.facts_todo after.variant tailV) ordered boundV
      have enter : PairedPath o p q bodyF bodyV := todo_pair o p q
        (by
          have step := step_loopTest_true (prep := ScanSplit.Quoted.colorPrep) (cond := ScanSplit.Quoted.colorCondition) (ann := ScanSplit.Quoted.colorAnnotation) (body := ScanSplit.Quoted.colorBody) (previous := previous) lexerS3 {p with todo := tailF} measure (positive ▸ truthF)
            (by rfl) checksP.2.1 (by rfl) (by rfl) checksP.2.2 (by dsimp [measure]; omega) decrease
          rwa [Split.restore_todo todoP] at step)
        (by
          have step := step_loopTest_true (prep := prep) (cond := condition) (ann := annotation) (body := body) (previous := previous) shapeProgram {q with todo := tailV} measure (positive ▸ truthV)
            (by rw [iteration_shape]; rfl) checksQ.2.1 extras_shape (by rfl) checksQ.2.2
            (by dsimp [measure]; omega) decrease
          rwa [Split.restore_todo todoQ] at step)
      have execBodyF := ScanSplit.Quoted.color_body_run (a := o.af) (pos := pos) (finish := o.finish)
        (fetch := Symbolic.byteFetch "b" o.af.source (o.af.n+64) p.state.mem) (by omega)
      obtain ⟨bodyOutV,execBodyV,bodyReadV⟩ := body_certificate o.av q.state.mem pos o.finish hnV inside boundV
      obtain ⟨bf,bv,increment,bodyFacts,frameBF,frameBV,effectBF,effectBV,agreeBF,agreeBV,todoBF,todoBV⟩ :=
        read_exec_pair (after.with_todo bodyF.todo bodyV.todo) rfl rfl execBodyF execBodyV
          (show Symbolic.read (ScanSplit.Quoted.colorBodyEnv pos o.finish) "i@1393" = .ok (u64 (pos+1)) from rfl) bodyReadV
      let tasksF := .loopHead ScanSplit.Quoted.colorPrep ScanSplit.Quoted.colorCondition
        ScanSplit.Quoted.colorAnnotation ScanSplit.Quoted.colorBody (some [measure]) :: tailF
      let tasksV := .loopHead prep condition annotation body (some [measure]) :: tailV
      have back : PairedPath o bf bv {bf with todo := tasksF} {bv with todo := tasksV} := todo_pair o bf bv
        (by
          have step := step_loopNext (prep := ScanSplit.Quoted.colorPrep) (cond := ScanSplit.Quoted.colorCondition) (ann := ScanSplit.Quoted.colorAnnotation) (body := ScanSplit.Quoted.colorBody) (rank := [measure]) lexerS3 {bf with todo := tailF}
          rwa [Split.restore_todo todoBF] at step)
        (by
          have step := step_loopNext (prep := prep) (cond := condition) (ann := annotation) (body := body) (rank := [measure]) shapeProgram {bv with todo := tailV}
          rwa [Split.restore_todo todoBV] at step)
      obtain ⟨t,u,next,remaining,lastFacts,lastTodoF,lastTodoV,lower,upper,restReadF,restReadV⟩ :=
        ih (o.finish-(pos+1)) (by omega) (pos+1) {bf with todo := tasksF} {bv with todo := tasksV}
          (some [measure]) rfl (bodyFacts.with_todo tasksF tasksV) (by omega) rfl rfl
          (Or.inr ⟨measure,rfl,by dsimp [measure]; omega⟩)
      have bodyReadF : ReadEffect keep f.frame p.state bf.state := by simpa only [prepF,frameP] using effectBF
      have bodyReadV : ReadEffect keep v.frame q.state bv.state := by simpa only [prepV,frameQ] using effectBV
      have frameBF' : bf.frame = f.frame := frameBF.trans frameP
      have frameBV' : bv.frame = v.frame := frameBV.trans frameQ
      have restF : ReadEffect keep f.frame bf.state t.state := by simpa only [frameBF'] using restReadF
      have restV : ReadEffect keep v.frame bv.state u.state := by simpa only [frameBV'] using restReadV
      exact ⟨t,u,next,head.trans (prepared.trans (enter.trans (increment.trans (back.trans remaining)))),
        lastFacts,lastTodoF,lastTodoV,by omega,upper,effectP.trans (bodyReadF.trans restF),effectQ.trans (bodyReadV.trans restV)⟩
    · have negative : admit o.af f.state.mem pos o.finish = false := Bool.eq_false_iff.mpr positive
      have exit : PairedPath o p q {p with todo := tailF} {q with todo := tailV} := todo_pair o p q
        (by
          have step := step_loopTest_false (prep := ScanSplit.Quoted.colorPrep) (cond := ScanSplit.Quoted.colorCondition) (ann := ScanSplit.Quoted.colorAnnotation) (body := ScanSplit.Quoted.colorBody) (previous := previous) lexerS3 {p with todo := tailF} (negative ▸ truthF)
          rwa [Split.restore_todo todoP] at step)
        (by
          have step := step_loopTest_false (prep := prep) (cond := condition) (ann := annotation) (body := body) (previous := previous) shapeProgram {q with todo := tailV} (negative ▸ truthV)
          rwa [Split.restore_todo todoQ] at step)
      exact ⟨_,_,pos,head.trans (prepared.trans exit),after.with_todo tailF tailV,rfl,rfl,
        Nat.le_refl _,ordered,effectP,effectQ⟩

theorem loop_pair (facts : Facts o f v pos o.finish) (ordered : pos ≤ o.finish) (bound : o.finish ≤ o.af.n)
    (todoF : f.todo = .stmt ScanSplit.Quoted.colorLoop :: tailF)
    (todoV : v.todo = .stmt loop :: tailV) :
    ∃ t u next, PairedPath o f v t u ∧ Facts o t u next o.finish ∧
      t.todo = tailF ∧ u.todo = tailV ∧ pos ≤ next ∧ next ≤ o.finish ∧
      ReadEffect keep f.frame f.state t.state ∧ ReadEffect keep v.frame v.state u.state := by
  let tasksF := .loopHead ScanSplit.Quoted.colorPrep ScanSplit.Quoted.colorCondition
    ScanSplit.Quoted.colorAnnotation ScanSplit.Quoted.colorBody none :: tailF
  let tasksV := .loopHead prep condition annotation body none :: tailV
  have first : PairedPath o f v {f with todo := tasksF} {v with todo := tasksV} := todo_pair o f v
    (by
      have step : Showcase.FragmentV1.step lexerS3 {f with todo := .stmt ScanSplit.Quoted.colorLoop :: tailF} =
          .next {f with todo := tasksF} := by rw [ScanSplit.Quoted.color_loop_shape]; rfl
      rwa [Split.restore_todo todoF] at step)
    (by
      have step : Showcase.FragmentV1.step shapeProgram {v with todo := .stmt loop :: tailV} =
          .next {v with todo := tasksV} := by rw [loop_shape]; rfl
      rwa [Split.restore_todo todoV] at step)
  obtain ⟨t,u,next,path,after,todoT,todoU,lower,upper,readF,readV⟩ :=
    loop_head_pair o tailF tailV bound (o.finish-pos) pos {f with todo := tasksF}
      {v with todo := tasksV} none rfl (facts.with_todo tasksF tasksV) ordered rfl rfl (Or.inl rfl)
  exact ⟨t,u,next,first.trans path,after,todoT,todoU,lower,upper,readF,readV⟩

#print axioms loop_head_pair
#print axioms loop_pair
end S4Shape.V2.ScanJoint.Quoted.Color
