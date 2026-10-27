import SInline.RootDedentBody
import SInline.RootRangeLoop
import SInline.RootLocalPair

-- @ref LLP 0002.003#118-s4-the-route — instantiate the single joint range induction for every prepared dedent emission iteration.
namespace SInline.RootIndentation.Dedent
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Indentation S4Shape.V2.RootJoint.Indentation.Dedent RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem replay (a : EntryInput) (c d : Config) (l : Line) (s : LexState) (count depth available : Nat) (restF restV : List Task)
    (ctx : LineContext a c l s count depth) (stack : IndentStack a c a.scratch count l.pos)
    (held : Inputs c (indentHeld (l.pos-s.base))) (pair : Stages.StatePair a (.afterSnapshot l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (rangeF : Inputs c (dedentRangeCode.inputs 0 available)) (rangeV : Inputs d (JointRange.inputsV dedentRangeCode 0 available))
    (codesV : Inputs d [("refusal@6753",u32 0),("bad_col@6782",u32 1)])
    (credit : Credit a s.ntok available) (limit : available≤5793)
    (todoF : c.todo = .stmt dedentLoop :: restF) (todoV : d.todo = .stmt loop :: restV) :
    ∃ t u, Path a c t ∧ RootTrace a inlineRoot (rootWrites a) [] d u ∧
      Stages.StatePair a (.afterSnapshot l.header.s.base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ LineContext a t l (emittedBy s available) count depth ∧
      IndentStack a t a.scratch count l.pos ∧ Inputs t (indentHeld (l.pos-s.base)) ∧
      Inputs u [("refusal@6753",u32 0),("bad_col@6782",u32 1)] ∧ t.todo=restF ∧ u.todo=restV := by
  let readonly := dedentProtected++["$rangeCursor243"]
  let Inv := fun c d i => LineContext a c l (emittedBy s i) count depth ∧ IndentStack a c a.scratch count l.pos ∧
    Inputs c (indentHeld (l.pos-s.base)) ∧ Stages.StatePair a (.afterSnapshot l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d) ∧
    Inputs c (dedentRangeCode.inputs i available) ∧ Inputs d (JointRange.inputsV dedentRangeCode i available) ∧
    Inputs d [("refusal@6753",u32 0),("bad_col@6782",u32 1)] ∧ Credit a (emittedBy s i).ntok (available-i) ∧ LiveFrame inlineRoot d
  have localInv : ∀ c d t u i, Inv c d i → Path a c t → RootTrace a inlineRoot (rootWrites a) [] d u →
      LocalEffect c.frame readonly c.state t.state → LocalEffect d.frame readonly d.state u.state → Inv t u i := by
    intro before variant after target i inv pathF pathV effectF effectV
    rcases inv with ⟨ctx,stack,held,pair,rangeF,rangeV,codesV,credit,actualLive⟩
    refine ⟨ctx.read_same pathF (ReadEffect.localUpdate effectF)
      (by simp [readonly,dedentProtected,tabProtected,LexState.values,LexState.names])
      (by simp [readonly,carryNames,dedentProtected,tabProtected]),
      read_stack_move (ReadEffect.localUpdate effectF) stack,
      local_inputs effectF pathF.effect.1 held (by simp [readonly,indentHeld,dedentProtected]),
      pair_of_locals pair actualLive pathF pathV effectF effectV ?_,
      local_inputs effectF pathF.effect.1 rangeF (by simp [readonly,dedentRangeCode,RangeCode.inputs,dedentProtected]),
      local_inputs effectV pathV.effect.1 rangeV (by simp [readonly,dedentRangeCode,JointRange.inputsV,S4Shape.V2.RootJoint.Indentation.JointRange.inputsV,dedentProtected]),
      local_inputs effectV pathV.effect.1 codesV (by simp [readonly,dedentProtected]),credit,Split.live_after actualLive pathV.effect⟩
    intro name member
    simp only [Stages.readNames,Stages.coreNames,Stages.lineNames,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with (((rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl)|(rfl|rfl|rfl|rfl))|(rfl|rfl|rfl)) <;>
      simp [readonly,dedentProtected,tabProtected,LexState.names]
  have body : ∀ c d i restF restV rank, Inv c d i → i<available →
      Inputs c [(dedentRangeCode.index,u64 i)] → Inputs d (code.indexInputs i) →
      c.todo = .stmt dedentRangeCode.body :: .loopNext dedentRangeCode.prep dedentRangeCode.cond dedentRangeCode.ann dedentRangeCode.body [rank] :: restF →
      d.todo = .stmt code.body :: .loopNext code.prep dedentRangeCode.cond code.ann code.body [rank] :: restV →
      ∃ t u, Path a c t ∧ RootTrace a inlineRoot (rootWrites a) [] d u ∧
        t.todo = .loopNext dedentRangeCode.prep dedentRangeCode.cond dedentRangeCode.ann dedentRangeCode.body [rank] :: restF ∧
        u.todo = .loopNext code.prep dedentRangeCode.cond code.ann code.body [rank] :: restV ∧ Inv t u (i+1) := by
    intro c d i restF restV rank inv inside indexF indexV todoF todoV
    obtain ⟨t,u,pathF,pathV,paired,ctx,stack,held,rangeF,rangeV,codesV,credit,tTodo,uTodo⟩ := body_replay a c d l
      (emittedBy s i) count depth i available _ _ inv.1 inv.2.1 inv.2.2.1 inv.2.2.2.1 inv.2.2.2.2.2.2.2.2 inv.2.2.2.2.1 inv.2.2.2.2.2.1
      inv.2.2.2.2.2.2.1 inv.2.2.2.2.2.2.2.1 inside limit todoF todoV
    have states : PushEmit.emitted (emittedBy s i)=emittedBy s (i+1) := emittedBy_succ s i
    exact ⟨t,u,pathF,pathV,tTodo,uTodo,by simpa only [states] using ctx,stack,held,paired,rangeF,rangeV,codesV,
      by simpa only [states] using credit,Split.live_after inv.2.2.2.2.2.2.2.2 pathV.effect⟩
  let startF := {c with todo := .loopHead dedentRangeCode.prep dedentRangeCode.cond dedentRangeCode.ann dedentRangeCode.body none :: restF}
  let startV := {d with todo := .loopHead code.prep dedentRangeCode.cond code.ann code.body none :: restV}
  have firstF : Path a c startF := Split.Path.todoStep a ctx.current.2.1 (by
    simp only [step,perform,todoF,←dedent_range_shape,RangeCode.loop,performStmt,Pure.pure,Except.pure])
  have firstV : RootTrace a inlineRoot (rootWrites a) [] d startV := RootTrace.todoStep a liveV (by
    simp only [step,perform,todoV,loop_shape,performStmt,Pure.pure,Except.pure])
  have initial : Inv c d 0 := by
    simp only [Inv,emittedBy_zero,Nat.sub_zero]
    exact ⟨ctx,stack,held,pair,rangeF,rangeV,codesV,credit,liveV⟩
  obtain ⟨t,u,pathF,pathV,tTodo,uTodo,final⟩ := JointRange.finish a dedentRangeCode code available limit readonly
    (by simp [readonly,dedentRangeCode,dedentProtected,tabProtected,LexState.names])
    (by simp [readonly,LaserFragment.fn_935,paramNames,dedentProtected,tabProtected])
    (by have same : inlineRoot.params.flatMap paramNames = LaserFragment.fn_935.params.flatMap paramNames := rfl
        rw [same]; simp [readonly,LaserFragment.fn_935,paramNames,dedentProtected,tabProtected])
    Inv (fun c d i inv => inv.1.current.2.1) (fun c d i inv => inv.2.2.2.2.2.2.2.2)
    (fun c d i inv => inv.2.2.2.2.1) (fun c d i inv => inv.2.2.2.2.2.1) localInv body available startF startV 0 none restF restV
    (by omega) (localInv c d startF startV 0 initial firstF firstV (LocalEffect.refl _ _ _) (LocalEffect.refl _ _ _))
    (Nat.zero_le _) (Or.inl rfl) rfl rfl
  exact ⟨t,u,firstF.trans pathF,firstV.trans pathV,final.2.2.2.1,final.1,final.2.1,final.2.2.1,final.2.2.2.2.2.2.1,tTodo,uTodo⟩

#print axioms replay
end SInline.RootIndentation.Dedent
