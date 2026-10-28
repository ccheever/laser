import SInline.RootSuccessCode
import SInline.RootAttributeStep

-- @ref LLP 0002.003#118-s4-the-route — execute the actual zero-refusal selection of the success continuation.
namespace SInline.RootSuccessSelection
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape S4Shape.V2.RootMemory RootSplit RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 3000000
set_option backward.isDefEq.respectTransparency false

def prep : Stmt := match RootSuccessCode.recovery with | .ite p _ _ _ => p | _ => .skip
def test : Expr := match RootSuccessCode.recovery with | .ite _ e _ _ => e | _ => .lit (.bool true)
def failure : Stmt := match RootSuccessCode.recovery with | .ite _ _ s _ => s | _ => .skip
theorem shape : RootSuccessCode.recovery = .ite prep test failure RootSuccessCode.success := rfl
theorem test_shape : test = .boolNot (.binary .eq .unsigned (.local "refusal@6753") (.lit (u32 0))) := rfl
theorem prep_exec : Symbolic.exec S4Shape.V2.shapeRoot.locals keep Symbolic.noLengths recoveryEnv prep = .ok (recoveryEnv,none) := rfl
theorem test_eval : Symbolic.eval recoveryEnv Symbolic.noLengths test = .ok (.bool false) := by
  simp [test_shape,Symbolic.eval,Symbolic.read,recoveryEnv,u32,unsigned_eq,Value.asBool,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem replay (a : EntryInput) (c d : Config) (s : LexState) (count paid : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count paid)
    (liveV : LiveFrame inlineRoot d)
    (pair : Stages.StatePair a (.recovery base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d)) (input : Inputs c recoveryEnv) :
    ∃ t u, Nonempty (FrozenEmit.SourcePrefix (rootWrites a) {c with todo := .stmt recovery :: c.todo} t) ∧
      Nonempty (RootPath.Prefix (rootWrites a) {d with todo := .stmt RootSuccessCode.recovery :: d.todo} u) ∧
      Current a t s count ∧ IndentStack a t a.scratch count paid ∧
      Stages.StatePair a (.recovery base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ Keeps keep c t ∧ Keeps keep d u ∧
      t.todo = .stmt Structural.success :: c.todo ∧ u.todo = .stmt RootSuccessCode.success :: d.todo ∧ LiveFrame inlineRoot u := by
  have inputV : Inputs d recoveryEnv := by
    intro nv member
    have equal : nv = ("refusal@6753",u32 0) := by simpa [recoveryEnv] using member
    subst nv
    exact ProjectionObservations.plain_reads _ _ _ "refusal@6753" _
      ((pair.reads "refusal@6753" (by simp [Stages.readNames])).symm.trans
        (input ("refusal@6753",u32 0) (by simp [recoveryEnv])))
  obtain ⟨p,q,preparedF,preparedV,effectF,effectV,paired,keepF,keepV,agreeF,agreeV⟩ := RootAttributeStep.pure a
    {c with todo := .branch Structural.test Structural.failure Structural.success :: c.todo}
    {d with todo := .branch test failure RootSuccessCode.success :: d.todo}
    testPrep prep _ _ _ _ (Split.live_todo current.2.1 _) (AttributeStep.pair_todo pair _ _) (Split.live_todo liveV _)
    input inputV recovery_prep_exec prep_exec
  have testedF : evalBool p.frame p.state Structural.test = .ok false := by
    unfold evalBool
    rw [Symbolic.eval_sound agreeF (Symbolic.noLengths_sound _ _) Structural.test (.bool false) recovery_prep_test]
    rfl
  have testedV : evalBool q.frame q.state test = .ok false := by
    unfold evalBool
    rw [Symbolic.eval_sound agreeV (Symbolic.noLengths_sound _ _) test (.bool false) test_eval]
    rfl
  have pTodo : p.todo = .branch Structural.test Structural.failure Structural.success :: c.todo := normal_todo preparedF
  have qTodo : q.todo = .branch test failure RootSuccessCode.success :: d.todo := normal_todo preparedV
  let t := {p with todo := .stmt Structural.success :: c.todo}
  let u := {q with todo := .stmt RootSuccessCode.success :: d.todo}
  have selectedF : step lexerS3 p = .next t := by simp only [step,perform,pTodo,testedF,t]; rfl
  have selectedV : step inlineProgram q = .next u := by simp only [step,perform,qTodo,testedV,u]; rfl
  have pathF : FrozenEmit.SourcePrefix (rootWrites a) {c with todo := .stmt recovery :: c.todo} t := by
    refine ⟨preparedF.count+2,?_,CallLockstep.effect_bytes (effectF.weaken (fun _ h => h.elim))⟩
    rw [recovery_shape]
    exact (Steps.cons rfl preparedF.segment.path).trans (.single selectedF)
  have pathV : RootPath.Prefix (rootWrites a) {d with todo := .stmt RootSuccessCode.recovery :: d.todo} u := by
    refine ⟨preparedV.count+2,?_,CallLockstep.effect_bytes (effectV.weaken (fun _ h => h.elim))⟩
    rw [shape]
    exact (Steps.cons rfl preparedV.segment.path).trans (.single selectedV)
  have after := current_after_attrs current (effectF.weaken (fun _ h => h.elim)) preparedF.immutable keepF
  exact ⟨t,u,⟨pathF⟩,⟨pathV⟩,current_todo after t.todo,
    stack_after_attrs current.1 (effectF.weaken (fun _ h => h.elim)) stack,
    AttributeStep.pair_todo paired _ _,keepF,keepV,rfl,rfl,Split.live_todo (Split.live_after (Split.live_todo liveV _) effectV) _⟩

#print axioms replay
end SInline.RootSuccessSelection
