import SInline.RootClearPair
import SInline.RootRangeLoop
import SInline.RootLocalPair

-- @ref LLP 0002.003#118-s4-the-route — instantiate the single joint range induction for every initialized attribute-clear iteration.
namespace SInline.RootIndentation.Clear
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Indentation S4Shape.V2.RootJoint.Indentation.Clear RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem replay (a : EntryInput) (c d : Config) (l : Line) (s : LexState) (count depth : Nat) (restF restV : List Task)
    (ctx : LineContext a c l s count depth) (stack : IndentStack a c a.scratch count l.pos)
    (held : Inputs c (indentHeld (l.pos-s.base))) (pair : Stages.StatePair a (.afterSnapshot l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (rangeF : Inputs c (clearRangeCode.inputs 0 count)) (rangeV : Inputs d (JointRange.inputsV clearRangeCode 0 count))
    (codesV : Inputs d [("refusal@6753",u32 0),("bad_col@6782",u32 1)])
    (todoF : c.todo = .stmt clearLoop :: restF) (todoV : d.todo = .stmt loop :: restV) :
    ∃ t u, Path a c t ∧ RootTrace a inlineRoot (rootWrites a) [] d u ∧
      Stages.StatePair a (.afterSnapshot l.header.s.base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ LineContext a t l s count depth ∧
      IndentStack a t a.scratch count l.pos ∧ Inputs t (indentHeld (l.pos-s.base)) ∧
      Inputs u [("refusal@6753",u32 0),("bad_col@6782",u32 1)] ∧ t.todo=restF ∧ u.todo=restV := by
  let readonly := clearProtected++["$rangeCursor250"]
  let Inv := fun c d i => LineContext a c l s count depth ∧ IndentStack a c a.scratch count l.pos ∧
    Inputs c (indentHeld (l.pos-s.base)) ∧ Stages.StatePair a (.afterSnapshot l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d) ∧
    Inputs c (clearRangeCode.inputs i count) ∧ Inputs d (JointRange.inputsV clearRangeCode i count) ∧
    Inputs d [("refusal@6753",u32 0),("bad_col@6782",u32 1)] ∧ LiveFrame inlineRoot d
  have localInv : ∀ c d t u i, Inv c d i → Path a c t → RootTrace a inlineRoot (rootWrites a) [] d u →
      LocalEffect c.frame readonly c.state t.state → LocalEffect d.frame readonly d.state u.state → Inv t u i := by
    intro before variant after target i inv pathF pathV effectF effectV
    rcases inv with ⟨ctx,stack,held,pair,rangeF,rangeV,codesV,actualLive⟩
    refine ⟨ctx.read_same pathF (ReadEffect.localUpdate effectF)
      (by simp [readonly,clearProtected,tabProtected,LexState.values,LexState.names])
      (by simp [readonly,carryNames,clearProtected,tabProtected]),
      read_stack_move (ReadEffect.localUpdate effectF) stack,
      local_inputs effectF pathF.effect.1 held (by simp [readonly,indentHeld,clearProtected]),
      pair_of_locals pair actualLive pathF pathV effectF effectV ?_,
      local_inputs effectF pathF.effect.1 rangeF (by simp [readonly,clearRangeCode,RangeCode.inputs,clearProtected]),
      local_inputs effectV pathV.effect.1 rangeV (by simp [readonly,clearRangeCode,JointRange.inputsV,S4Shape.V2.RootJoint.Indentation.JointRange.inputsV,clearProtected]),
      local_inputs effectV pathV.effect.1 codesV (by simp [readonly,clearProtected]),Split.live_after actualLive pathV.effect⟩
    intro name member
    simp only [Stages.readNames,Stages.coreNames,Stages.lineNames,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with (((rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl)|(rfl|rfl|rfl|rfl))|(rfl|rfl|rfl)) <;>
      simp [readonly,clearProtected,tabProtected,LexState.names]
  have body : ∀ c d i restF restV rank, Inv c d i → i<count →
      Inputs c [(clearRangeCode.index,u64 i)] → Inputs d [(clearRangeCode.index,u64 i)] →
      c.todo = .stmt clearRangeCode.body :: .loopNext clearRangeCode.prep clearRangeCode.cond clearRangeCode.ann clearRangeCode.body [rank] :: restF →
      d.todo = .stmt code.body :: .loopNext clearRangeCode.prep clearRangeCode.cond code.ann code.body [rank] :: restV →
      ∃ t u, Path a c t ∧ RootTrace a inlineRoot (rootWrites a) [] d u ∧
        t.todo = .loopNext clearRangeCode.prep clearRangeCode.cond clearRangeCode.ann clearRangeCode.body [rank] :: restF ∧
        u.todo = .loopNext clearRangeCode.prep clearRangeCode.cond code.ann code.body [rank] :: restV ∧ Inv t u (i+1) := by
    intro c d i restF restV rank inv inside indexF indexV todoF todoV
    obtain ⟨t,u,pathF,pathV,paired,ctx,stack,held,rangeF,rangeV,codesV,tTodo,uTodo⟩ := body_pair a c d l s count depth i _ _
      inv.1 inv.2.1 inv.2.2.1 inv.2.2.2.1 inv.2.2.2.2.2.2.2 inv.2.2.2.2.1 inv.2.2.2.2.2.1 indexF indexV inv.2.2.2.2.2.2.1 inside todoF todoV
    exact ⟨t,u,pathF,pathV,tTodo,uTodo,ctx,stack,held,paired,rangeF,rangeV,codesV,Split.live_after inv.2.2.2.2.2.2.2 pathV.effect⟩
  let startF := {c with todo := .loopHead clearRangeCode.prep clearRangeCode.cond clearRangeCode.ann clearRangeCode.body none :: restF}
  let startV := {d with todo := .loopHead clearRangeCode.prep clearRangeCode.cond code.ann code.body none :: restV}
  have firstF : Path a c startF := Split.Path.todoStep a ctx.current.2.1 (by
    simp only [step,perform,todoF,←clear_range_shape,RangeCode.loop,performStmt,Pure.pure,Except.pure])
  have firstV : RootTrace a inlineRoot (rootWrites a) [] d startV := RootTrace.todoStep a liveV (by
    simp only [step,perform,todoV,loop,S4Shape.V2.RootJoint.Indentation.Clear.loop_shape,performStmt,Pure.pure,Except.pure])
  have initial : Inv c d 0 := ⟨ctx,stack,held,pair,rangeF,rangeV,codesV,liveV⟩
  obtain ⟨t,u,pathF,pathV,tTodo,uTodo,final⟩ := JointRange.finish a clearRangeCode code count stack.2.1 readonly
    (by simp [readonly,clearRangeCode,clearProtected,tabProtected,LexState.names])
    (by simp [readonly,LaserFragment.fn_935,paramNames,clearProtected,tabProtected])
    (by have same : inlineRoot.params.flatMap paramNames = LaserFragment.fn_935.params.flatMap paramNames := rfl
        rw [same]; simp [readonly,LaserFragment.fn_935,paramNames,clearProtected,tabProtected])
    Inv (fun c d i inv => inv.1.current.2.1) (fun c d i inv => inv.2.2.2.2.2.2.2)
    (fun c d i inv => inv.2.2.2.2.1) (fun c d i inv => inv.2.2.2.2.2.1) localInv body count startF startV 0 none restF restV
    (by omega) (localInv c d startF startV 0 initial firstF firstV (LocalEffect.refl _ _ _) (LocalEffect.refl _ _ _))
    (Nat.zero_le _) (Or.inl rfl) rfl rfl
  exact ⟨t,u,firstF.trans pathF,firstV.trans pathV,final.2.2.2.1,final.1,final.2.1,final.2.2.1,final.2.2.2.2.2.2.1,tTodo,uTodo⟩

#print axioms replay
end SInline.RootIndentation.Clear
