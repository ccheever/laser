import S4Shape.V2.ScanJoint.StringBodyRow

-- @ref LLP 0002.003#118-s4-the-route — one cursor-rank induction executes both string loops over their common finite body row.
namespace S4Shape.V2.ScanJoint.Quoted.StringLiteral
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress (BodyPoint LoadedPoint)
set_option maxRecDepth 32768
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false

theorem head_pair (row : BodyReplay) (o : ScanProgress.Origin) (tailF tailV : List Task) (bound : o.finish ≤ o.af.n) :
    ∀ rank pos f v previous, o.finish-pos = rank → Facts o f v pos → pos ≤ o.finish →
      f.todo = .loopHead ScanSplit.Quoted.quotePrep ScanSplit.Quoted.quoteCondition ScanSplit.Quoted.quoteAnnotation ScanSplit.Quoted.quoteBody previous :: tailF →
      v.todo = .loopHead prep condition annotation body previous :: tailV →
      (previous = none ∨ ∃ old, previous = some [old] ∧ o.finish-pos < old) →
      ∃ t u next, PairedPath o f v t u ∧ Color.Facts o t u next o.finish ∧ pos ≤ next ∧ next ≤ o.finish ∧
        ReadEffect Color.keep f.frame f.state t.state ∧ ReadEffect Color.keep v.frame v.state u.state ∧
        Stopped tailF tailV t u := by
  intro rank
  induction rank using Nat.strongRecOn with
  | ind rank ih =>
    intro pos f v previous rankEq facts ordered todoF todoV decrease
    have hn : o.af.n ≤ 16777214 := facts.color.frozen.source.1.1.1
    have checksF := ScanSplit.Quoted.quote_checks facts.color.frozen.source pos o.finish ordered bound facts.color.frozen.inputs
    have boundV : o.finish ≤ o.av.n := by simpa only [o.same.2.2.2.2.1] using bound
    have checksV := target_checks facts.color.variant ordered boundV
    let testF := .loopTest ScanSplit.Quoted.quotePrep ScanSplit.Quoted.quoteCondition ScanSplit.Quoted.quoteAnnotation ScanSplit.Quoted.quoteBody previous :: tailF
    let testV := .loopTest prep condition annotation body previous :: tailV
    let f0 := {f with todo := .stmt ScanSplit.Quoted.quotePrep :: testF}
    let v0 := {v with todo := .stmt prep :: testV}
    have head : PairedPath o f v f0 v0 := todo_pair o f v
      (by
        have step := step_loopHead (prep := ScanSplit.Quoted.quotePrep) (cond := ScanSplit.Quoted.quoteCondition)
          (ann := ScanSplit.Quoted.quoteAnnotation) (body := ScanSplit.Quoted.quoteBody) (previous := previous) lexerS3 {f with todo := tailF} checksF.1
        rwa [Split.restore_todo todoF] at step)
      (by
        have step := step_loopHead (prep := prep) (cond := condition) (ann := annotation) (body := body)
          (previous := previous) shapeProgram {v with todo := tailV} checksV.1
        rwa [Split.restore_todo todoV] at step)
    obtain ⟨p,q,prepared,after_,readP,readQ,todoP,todoQ,testP,testQ⟩ :=
      prepare_pair (facts.with_todo f0.todo v0.todo) ordered bound rfl rfl
    have prefix_ := head.trans prepared
    by_cases inside : pos < o.finish
    · let nextF := .loopNext ScanSplit.Quoted.quotePrep ScanSplit.Quoted.quoteCondition ScanSplit.Quoted.quoteAnnotation ScanSplit.Quoted.quoteBody [o.finish-pos] :: tailF
      let nextV := .loopNext prep condition annotation body [o.finish-pos] :: tailV
      let bodyF := {p with todo := .stmt ScanSplit.Quoted.quoteBody :: nextF}
      let bodyV := {q with todo := .stmt body :: nextV}
      have checksP := ScanSplit.Quoted.quote_checks after_.color.frozen.source pos o.finish ordered bound after_.color.frozen.inputs
      have checksQ := target_checks after_.color.variant ordered boundV
      have enter : PairedPath o p q bodyF bodyV := todo_pair o p q
        (by
          have step := step_loopTest_true (prep := ScanSplit.Quoted.quotePrep) (cond := ScanSplit.Quoted.quoteCondition)
            (ann := ScanSplit.Quoted.quoteAnnotation) (body := ScanSplit.Quoted.quoteBody) (previous := previous)
            lexerS3 {p with todo := tailF} (o.finish-pos) (by simpa [inside] using testP)
            (by rfl) checksP.2.1 (by rfl) (by rfl) checksP.2.2 (by omega) decrease
          rwa [Split.restore_todo todoP] at step)
        (by
          have step := step_loopTest_true (prep := prep) (cond := condition) (ann := annotation) (body := body)
            (previous := previous) shapeProgram {q with todo := tailV} (o.finish-pos) (by simpa [inside] using testQ)
            (by rw [iteration_shape]; rfl) checksQ.2.1 extras_shape (by rfl) checksQ.2.2 (by omega) decrease
          rwa [Split.restore_todo todoQ] at step)
      obtain ⟨bp⟩ := row o bodyF bodyV pos tailF tailV (after_.with_todo bodyF.todo bodyV.todo) inside bound rfl rfl
      have bodyReadF : ReadEffect Color.keep f.frame p.state bp.frozen.state := by simpa only [bodyF,prefix_.frozen.frame] using bp.frozenRead
      have bodyReadV : ReadEffect Color.keep v.frame q.state bp.variant.state := by simpa only [bodyV,prefix_.variant.frame] using bp.variantRead
      have prefixBody := prefix_.trans (enter.trans bp.path)
      have totalF := readP.trans bodyReadF
      have totalV := readQ.trans bodyReadV
      rcases bp.result with ⟨closedF,closedV,todoBF,todoBV⟩ | stopped
      · let tasksF := .loopHead ScanSplit.Quoted.quotePrep ScanSplit.Quoted.quoteCondition ScanSplit.Quoted.quoteAnnotation ScanSplit.Quoted.quoteBody (some [o.finish-pos]) :: tailF
        let tasksV := .loopHead prep condition annotation body (some [o.finish-pos]) :: tailV
        have back : PairedPath o bp.frozen bp.variant {bp.frozen with todo := tasksF} {bp.variant with todo := tasksV} := todo_pair o _ _
          (by
            have step := step_loopNext (prep := ScanSplit.Quoted.quotePrep) (cond := ScanSplit.Quoted.quoteCondition)
              (ann := ScanSplit.Quoted.quoteAnnotation) (body := ScanSplit.Quoted.quoteBody) (rank := [o.finish-pos]) lexerS3 {bp.frozen with todo := tailF}
            rwa [Split.restore_todo todoBF] at step)
          (by
            have step := step_loopNext (prep := prep) (cond := condition) (ann := annotation) (body := body)
              (rank := [o.finish-pos]) shapeProgram {bp.variant with todo := tailV}
            rwa [Split.restore_todo todoBV] at step)
        have nextFacts : Facts o bp.frozen bp.variant bp.next := ⟨bp.facts,closedF,closedV⟩
        obtain ⟨t,u,next,remaining,lastFacts,lower,upper,readT,readU,stopped⟩ :=
          ih (o.finish-bp.next) (by have := bp.advance; have := bp.bound; omega)
            bp.next {bp.frozen with todo := tasksF} {bp.variant with todo := tasksV} (some [o.finish-pos])
            rfl (nextFacts.with_todo tasksF tasksV) bp.bound rfl rfl
            (Or.inr ⟨o.finish-pos,rfl,by have := bp.advance; omega⟩)
        have restReadF : ReadEffect Color.keep f.frame bp.frozen.state t.state := by simpa only [prefixBody.frozen.frame] using readT
        have restReadV : ReadEffect Color.keep v.frame bp.variant.state u.state := by simpa only [prefixBody.variant.frame] using readU
        exact ⟨t,u,next,prefixBody.trans (back.trans remaining),lastFacts,by have := bp.advance; omega,upper,
          totalF.trans restReadF,totalV.trans restReadV,stopped⟩
      · exact ⟨bp.frozen,bp.variant,bp.next,prefixBody,bp.facts,Nat.le_of_lt bp.advance,bp.bound,totalF,totalV,stopped⟩
    · have exit : PairedPath o p q {p with todo := tailF} {q with todo := tailV} := todo_pair o p q
        (by
          have step := step_loopTest_false (prep := ScanSplit.Quoted.quotePrep) (cond := ScanSplit.Quoted.quoteCondition)
            (ann := ScanSplit.Quoted.quoteAnnotation) (body := ScanSplit.Quoted.quoteBody) (previous := previous) lexerS3 {p with todo := tailF} (by simpa [inside] using testP)
          rwa [Split.restore_todo todoP] at step)
        (by
          have step := step_loopTest_false (prep := prep) (cond := condition) (ann := annotation) (body := body)
            (previous := previous) shapeProgram {q with todo := tailV} (by simpa [inside] using testQ)
          rwa [Split.restore_todo todoQ] at step)
      exact ⟨_,_,pos,prefix_.trans exit,after_.color.with_todo _ _,Nat.le_refl _,ordered,readP,readQ,
        Or.inr ⟨false,after_.closedF,after_.closedV,rfl,rfl⟩⟩

theorem loop_of_body (row : BodyReplay) : LoopReplay := by
  intro o b r q sp
  let tailF := .stmt (after false) :: Identifier.commitRest false o b
  let tailV := .stmt (after true) :: Identifier.commitRest true o b
  let tasksF := .loopHead ScanSplit.Quoted.quotePrep ScanSplit.Quoted.quoteCondition ScanSplit.Quoted.quoteAnnotation ScanSplit.Quoted.quoteBody none :: tailF
  let tasksV := .loopHead prep condition annotation body none :: tailV
  have enter : PairedPath o sp.frozen sp.variant {sp.frozen with todo := tasksF} {sp.variant with todo := tasksV} := todo_pair o _ _
    (by
      have step := step_while (prep := ScanSplit.Quoted.quotePrep) (cond := ScanSplit.Quoted.quoteCondition)
        (ann := ScanSplit.Quoted.quoteAnnotation) (body := ScanSplit.Quoted.quoteBody) lexerS3 {sp.frozen with todo := tailF}
      rw [←ScanSplit.Quoted.quote_loop_shape] at step
      change Showcase.FragmentV1.step lexerS3 {sp.frozen with todo := .stmt (loop false) :: tailF} = _ at step
      rwa [Split.restore_todo sp.frozenTodo] at step)
    (by
      have step := step_while (prep := prep) (cond := condition) (ann := annotation) (body := body) shapeProgram {sp.variant with todo := tailV}
      rwa [←loop_shape,Split.restore_todo sp.variantTodo] at step)
  have facts : Facts o sp.frozen sp.variant (b.cursor+1) := ⟨sp.facts,sp.closedF,sp.closedV⟩
  obtain ⟨f,v,next,path,lastFacts,lower,upper,readF,readV,stopped⟩ := head_pair row o tailF tailV q.sync.finish_bound
    (o.finish-(b.cursor+1)) (b.cursor+1) {sp.frozen with todo := tasksF} {sp.variant with todo := tasksV} none
    rfl (facts.with_todo tasksF tasksV) (by have := b.inside; omega) rfl rfl (Or.inl rfl)
  exact ⟨⟨f,v,next,enter.trans path,lastFacts,readF,readV,lower,upper,stopped⟩⟩

#print axioms head_pair
#print axioms loop_of_body
end S4Shape.V2.ScanJoint.Quoted.StringLiteral
