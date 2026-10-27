import SInline.RootRangeControl

-- @ref LLP 0002.003#118-s4-the-route — a shared two-program range driver checks both actual headers and ranks before replaying each body once.
namespace SInline.RootIndentation.JointRange
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Indentation.JointRange RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem finish (a : EntryInput) (r : RangeCode) (v : Code r) (limit : Nat) (bound : limit ≤ 5793)
    (readonly : List Name) (indexWritable : r.index ∉ readonly)
    (paramsF : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ readonly)
    (paramsV : ∀ n ∈ inlineRoot.params.flatMap paramNames, n ∈ readonly)
    (Inv : Config → Config → Nat → Prop)
    (liveF : ∀ c d i, Inv c d i → LiveFrame LaserFragment.fn_935 c)
    (liveV : ∀ c d i, Inv c d i → LiveFrame inlineRoot d)
    (inputsF : ∀ c d i, Inv c d i → Inputs c (r.inputs i limit))
    (inputsV : ∀ c d i, Inv c d i → Inputs d (inputsV r i limit))
    (localInv : ∀ c d t u i, Inv c d i → Path a c t → RootTrace a inlineRoot (rootWrites a) [] d u →
      LocalEffect c.frame readonly c.state t.state → LocalEffect d.frame readonly d.state u.state → Inv t u i)
    (body : ∀ c d i restF restV rank, Inv c d i → i < limit →
      Inputs c [(r.index,u64 i)] → Inputs d (v.indexInputs i) →
      c.todo = .stmt r.body :: .loopNext r.prep r.cond r.ann r.body [rank] :: restF →
      d.todo = .stmt v.body :: .loopNext v.prep r.cond v.ann v.body [rank] :: restV →
      ∃ t u, Path a c t ∧ RootTrace a inlineRoot (rootWrites a) [] d u ∧
        t.todo = .loopNext r.prep r.cond r.ann r.body [rank] :: restF ∧
        u.todo = .loopNext v.prep r.cond v.ann v.body [rank] :: restV ∧ Inv t u (i+1)) :
    ∀ remaining c d i previous restF restV, limit-i=remaining → Inv c d i → i ≤ limit →
      (previous=none ∨ ∃ old, previous=some [old] ∧ 9007199254740991-i<old) →
      c.todo = .loopHead r.prep r.cond r.ann r.body previous :: restF →
      d.todo = .loopHead v.prep r.cond v.ann v.body previous :: restV →
      ∃ t u, Path a c t ∧ RootTrace a inlineRoot (rootWrites a) [] d u ∧ t.todo=restF ∧ u.todo=restV ∧ Inv t u limit := by
  intro remaining
  induction remaining using Nat.strongRecOn with
  | ind remaining ih =>
    intro c d i previous restF restV equation inv inside decrease todoF todoV
    let startF := {c with todo := .stmt r.prep :: .loopTest r.prep r.cond r.ann r.body previous :: restF}
    let startV := {d with todo := .stmt v.prep :: .loopTest v.prep r.cond v.ann v.body previous :: restV}
    have firstF : Path a c startF := Split.Path.todoStep a (liveF c d i inv) (by
      have rule := step_loopHead lexerS3 {c with todo := restF} (prep := r.prep) (cond := r.cond)
        (body := r.body) (previous := previous) (r.invariants_checked _ i limit (inputsF c d i inv) (by omega))
      simpa only [Split.restore_todo todoF] using rule)
    have firstV : RootTrace a inlineRoot (rootWrites a) [] d startV := RootTrace.todoStep a (liveV c d i inv) (by
      have rule := step_loopHead inlineProgram {d with todo := restV} (prep := v.prep) (cond := r.cond)
        (body := v.body) (previous := previous) (invariantsV v (inputsV c d i inv))
      simpa only [Split.restore_todo todoV] using rule)
    have startInv := localInv c d startF startV i inv firstF firstV (LocalEffect.refl _ _ _) (LocalEffect.refl _ _ _)
    have cursorF : Inputs startF [(r.cursor,u64 i)] := by
      intro nv member; have eq := List.mem_singleton.mp member; subst nv
      exact inputsF startF startV i startInv _ (by simp [RangeCode.inputs])
    have cursorV : Inputs startV [(r.cursor,u64 i)] := by
      intro nv member; have eq := List.mem_singleton.mp member; subst nv
      exact inputsV startF startV i startInv _ (by simp [JointRange.inputsV,S4Shape.V2.RootJoint.Indentation.JointRange.inputsV])
    obtain ⟨p,prepF,pTodo,pFrame,pCallers,pEffect,pAgree⟩ := IndentScan.scalar_path a startF r.prep
      (.loopTest r.prep r.cond r.ann r.body previous :: restF) (liveF startF startV i startInv) rfl
      (agrees_of_inputs cursorF) paramsF (indexExecF r indexWritable i)
    obtain ⟨q,prepV,qTodo,qFrame,qCallers,qEffect,qAgree⟩ := RootScalarPath.scalar_path a startV v.prep
      (.loopTest v.prep r.cond v.ann v.body previous :: restV) (liveV startF startV i startInv) rfl
      (agrees_of_inputs cursorV) paramsV (ExtendLocals.core_pure S4Shape.V2.shapeRoot.locals inlineRoot.locals CallerDeclarations.root _ _ _ _ _ _ (indexExecV v indexWritable i))
    have prepInv := localInv startF startV p q i startInv prepF prepV pEffect qEffect
    have testF := r.condition_checked p i limit (inputsF p q i prepInv) (by omega) bound
    have testV := conditionV (inputsV p q i prepInv) (by omega) bound
    by_cases more : i<limit
    · let b := {p with todo := .stmt r.body :: .loopNext r.prep r.cond r.ann r.body [9007199254740991-i] :: restF}
      let w := {q with todo := .stmt v.body :: .loopNext v.prep r.cond v.ann v.body [9007199254740991-i] :: restV}
      have trueF : Path a p b := Split.Path.todoStep a (liveF p q i prepInv) (by
        have rule := step_loopTest_true lexerS3 {p with todo := restF} (9007199254740991-i)
          (prep := r.prep) (cond := r.cond) (ann := r.ann) (body := r.body) (previous := previous)
          (by simpa [more] using testF) (by rw [r.iteration]; rfl) (by rw [r.checks]; rfl) r.extra
          (r.rank_sign _ (Split.live_todo (liveF p q i prepInv) _))
          (r.rank_value _ i limit (inputsF p q i prepInv) (by omega)) (by omega) decrease
        simpa only [Split.restore_todo pTodo] using rule)
      have trueV : RootTrace a inlineRoot (rootWrites a) [] q w := RootTrace.todoStep a (liveV p q i prepInv) (by
        have rule := step_loopTest_true inlineProgram {q with todo := restV} (9007199254740991-i)
          (prep := v.prep) (cond := r.cond) (ann := v.ann) (body := v.body) (previous := previous)
          (by simpa [more] using testV) (by rw [v.iteration]; rfl) (by rw [v.checks]; rfl) v.extra
          (rankSignV v (Split.live_todo (liveV p q i prepInv) _))
          (rankValueV v (inputsV p q i prepInv) (by omega)) (by omega) decrease
        simpa only [Split.restore_todo qTodo] using rule)
      have bodyInv := localInv p q b w i prepInv trueF trueV (LocalEffect.refl _ _ _) (LocalEffect.refl _ _ _)
      have indexF : Inputs b [(r.index,u64 i)] := inputs_of_agrees pAgree (by simp [Symbolic.read,Option.toExcept])
      have indexV : Inputs w (v.indexInputs i) := by
        apply inputs_of_agrees qAgree
        cases used : v.usesIndex <;> simp [Code.prepEnv,Code.indexInputs,used,Symbolic.read,Option.toExcept]
      obtain ⟨t,u,bodyF,bodyV,tTodo,uTodo,afterBody⟩ := body b w i restF restV (9007199254740991-i) bodyInv more indexF indexV rfl rfl
      let nextF := {t with todo := .loopHead r.prep r.cond r.ann r.body (some [9007199254740991-i]) :: restF}
      let nextV := {u with todo := .loopHead v.prep r.cond v.ann v.body (some [9007199254740991-i]) :: restV}
      have backF : Path a t nextF := Split.Path.todoStep a (liveF t u (i+1) afterBody) (by
        have rule := step_loopNext lexerS3 {t with todo := restF} (prep := r.prep) (cond := r.cond) (ann := r.ann) (body := r.body) (rank := [9007199254740991-i])
        simpa only [Split.restore_todo tTodo] using rule)
      have backV : RootTrace a inlineRoot (rootWrites a) [] u nextV := RootTrace.todoStep a (liveV t u (i+1) afterBody) (by
        have rule := step_loopNext inlineProgram {u with todo := restV} (prep := v.prep) (cond := r.cond) (ann := v.ann) (body := v.body) (rank := [9007199254740991-i])
        simpa only [Split.restore_todo uTodo] using rule)
      have nextInv := localInv t u nextF nextV (i+1) afterBody backF backV (LocalEffect.refl _ _ _) (LocalEffect.refl _ _ _)
      obtain ⟨f,g,tailF,tailV,fTodo,gTodo,final⟩ := ih (limit-(i+1)) (by omega) nextF nextV (i+1)
        (some [9007199254740991-i]) restF restV rfl nextInv (by omega) (Or.inr ⟨_,rfl,by omega⟩) rfl rfl
      exact ⟨f,g,firstF.trans (prepF.trans (trueF.trans (bodyF.trans (backF.trans tailF)))),
        firstV.trans (prepV.trans (trueV.trans (bodyV.trans (backV.trans tailV)))),fTodo,gTodo,final⟩
    · have equal : i=limit := by omega
      let t := {p with todo := restF}
      let u := {q with todo := restV}
      have exitF : Path a p t := Split.Path.todoStep a (liveF p q i prepInv) (by
        have rule := step_loopTest_false lexerS3 {p with todo := restF} (prep := r.prep) (cond := r.cond) (ann := r.ann) (body := r.body) (previous := previous) (by simpa [more] using testF)
        simpa only [Split.restore_todo pTodo] using rule)
      have exitV : RootTrace a inlineRoot (rootWrites a) [] q u := RootTrace.todoStep a (liveV p q i prepInv) (by
        have rule := step_loopTest_false inlineProgram {q with todo := restV} (prep := v.prep) (cond := r.cond) (ann := v.ann) (body := v.body) (previous := previous) (by simpa [more] using testV)
        simpa only [Split.restore_todo qTodo] using rule)
      have final := localInv p q t u i prepInv exitF exitV (LocalEffect.refl _ _ _) (LocalEffect.refl _ _ _)
      exact ⟨t,u,firstF.trans (prepF.trans exitF),firstV.trans (prepV.trans exitV),rfl,rfl,by simpa only [equal] using final⟩

#print axioms finish
end SInline.RootIndentation.JointRange
