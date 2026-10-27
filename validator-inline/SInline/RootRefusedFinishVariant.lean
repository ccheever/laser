import SInline.RootCleanFinishVariant
import SInline.RootSuccessCode
import S4Shape.V2.RootJoint.RefusedFinishVariant

-- @ref LLP 0002.003#118-s4-the-route — run the literal post-indentation reset and retain the actual scan-call continuation.
namespace SInline.RootIndentation.RefusedFinish
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Indentation S4Shape.V2.RootJoint.Indentation.RefusedFinish RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

abbrev seenEnvV := S4Shape.V2.RootJoint.Indentation.RefusedFinish.seenEnvV
abbrev finishEnvV := S4Shape.V2.RootJoint.Indentation.RefusedFinish.finishEnvV

theorem variant (a : EntryInput) (d : Config) (s : LexState) (count finish pos : Nat) (rest0 : List Task)
    (live : LiveFrame inlineRoot d)
    (todo : d.todo = .stmt (RootCode.rewrite ChangeCode.seenReset) :: .stmt (RootCode.rewrite ChangeCode.tail) :: rest0.map (CodeContext.task RootCode.rewrite))
    (inputs : Inputs d (finishEnv s count finish pos 2)) :
    ∃ u, RootTrace a inlineRoot (rootWrites a) [] d u ∧ u.frame=d.frame ∧ u.callers=d.callers ∧
      ReadEffect finishProtected d.frame d.state u.state ∧ Agrees u.frame u.state (finishEnvV s count finish pos) ∧
      u.todo = .stmt RootSuccessCode.recovery :: .stmt RootSuccessCode.advance :: rest0.map (CodeContext.task RootCode.rewrite) := by
  let rest := rest0.map (CodeContext.task RootCode.rewrite)
  have paramsV : ∀ name ∈ inlineRoot.params.flatMap paramNames, name ∈ finishProtected := by
    have params : inlineRoot.params.flatMap paramNames = ["n@4773","tok_cap@4807"] := rfl
    rw [params]; simp [finishProtected,tabProtected]
  obtain ⟨p,path1,tail1,frame1,callers1,effect1,agree1⟩ := RootScalarPath.scalar_path a d (RootCode.rewrite ChangeCode.seenReset) (.stmt (RootCode.rewrite ChangeCode.tail) :: rest0.map (CodeContext.task RootCode.rewrite))
    live todo (agrees_of_inputs inputs) paramsV (PureRewrite.extend RootCode.rewrite (CodeContext.inline_homomorphic _) S4Shape.V2.shapeRoot.locals inlineRoot.locals CallerDeclarations.root _ _ _ _ _ _ (S4Shape.V2.RootJoint.Indentation.RefusedFinish.seen_execV s count finish pos))
  obtain ⟨u,path2,tail2,frame2,callers2,effect2,agree2⟩ := variant_focus_read_path (fetch := fun _ _ _ => .error "no reads") a p finishSkipRoute (RootCode.rewrite ChangeCode.tail) rest
    (Split.live_after live path1.effect) tail1 agree1 paramsV (noLengths_sound _ _)
    (by intro state name idx field i value check mem initialized evaluated fetched; contradiction)
    (by
      have ran := FocusRewrite.execute RootCode.rewrite (CodeContext.inline_homomorphic _)
        (S4Shape.V2.RootJoint.Indentation.focusReadRunV finishProtected noLengths (fun _ _ _ => .error "no reads"))
        (focusReadRunV finishProtected noLengths (fun _ _ _ => .error "no reads")) (by
          intro env stmt env' run
          obtain ⟨⟨after,out⟩,ran,result⟩ := Hoare.Symbolic.bind_ok.mp run
          cases result
          unfold focusReadRunV
          rw [CoreReadRewrite.execute RootCode.rewrite (CodeContext.inline_homomorphic _) S4Shape.V2.shapeRoot.locals inlineRoot.locals
            CallerDeclarations.root _ _ _ _ _ _ _ ran]
          rfl) noLengths finishSkipRoute ChangeCode.tail rest0 _ _ _ (S4Shape.V2.RootJoint.Indentation.RefusedFinish.finish_focus_execV s count finish pos rest0)
      simpa only [List.map_cons,CodeContext.task] using ran)
  have live := Split.live_after (Split.live_after live path1.effect) path2.effect
  have skip : step inlineProgram u = .next {u with todo := .stmt RootSuccessCode.recovery :: .stmt RootSuccessCode.advance :: rest} := by
    have skipShape : RootCode.rewrite .skip = .skip := rfl
    simp only [step,perform,tail2,skipShape,performStmt,Pure.pure,Except.pure] <;> rfl
  exact ⟨{u with todo := .stmt RootSuccessCode.recovery :: .stmt RootSuccessCode.advance :: rest},
    path1.trans (path2.trans (RootTrace.todoStep a live skip)),frame2.trans frame1,callers2.trans callers1,
    (ReadEffect.localUpdate effect1).trans (by simpa only [frame1] using effect2),agree2,rfl⟩

#print axioms variant
end SInline.RootIndentation.RefusedFinish
