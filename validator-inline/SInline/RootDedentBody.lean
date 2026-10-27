import SInline.FocusAppend
import SInline.RootDedentCalls
import SInline.RootRangeLoop
import SInline.RootLocalPair
import SInline.RootFocusRead
import SInline.RootChangedAdmission

-- @ref LLP 0002.003#118-s4-the-route — one actual dedent emission consumes a prepared call then advances both real range cursors.
namespace SInline.RootIndentation.Dedent
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Indentation S4Shape.V2.RootJoint.Indentation.Dedent RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def code : JointRange.Code dedentRangeCode :=
  {S4Shape.V2.RootJoint.Indentation.Dedent.code with body := RootCode.rewrite S4Shape.V2.RootJoint.Indentation.Dedent.code.body}
def loop : Stmt := RootCode.rewrite S4Shape.V2.RootJoint.Indentation.Dedent.loop
abbrev incrementV := S4Shape.V2.RootJoint.Indentation.Dedent.incrementV

theorem loop_shape : loop = .while code.prep dedentRangeCode.cond code.ann code.body := rfl

private theorem protected_names (member : name ∈ Stages.readNames (.afterSnapshot base)) : name ∈ dedentProtected := by
  simp only [Stages.readNames,Stages.coreNames,Stages.lineNames,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with (((rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl)|(rfl|rfl|rfl|rfl))|(rfl|rfl|rfl)) <;>
    simp [dedentProtected,tabProtected,LexState.names]

theorem body_replay (a : EntryInput) (c d : Config) (l : Line) (s : LexState)
    (count depth i available : Nat) (restF restV : List Task)
    (ctx : LineContext a c l s count depth) (stack : IndentStack a c a.scratch count l.pos)
    (held : Inputs c (indentHeld (l.pos-s.base))) (pair : Stages.StatePair a (.afterSnapshot l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (rangeF : Inputs c (dedentRangeCode.inputs i available)) (rangeV : Inputs d (JointRange.inputsV dedentRangeCode i available))
    (codesV : Inputs d [("refusal@6753",u32 0),("bad_col@6782",u32 1)])
    (credit : Credit a s.ntok (available-i)) (more : i<available) (limit : available≤5793)
    (todoF : c.todo = .stmt dedentRangeCode.body :: restF) (todoV : d.todo = .stmt code.body :: restV) :
    ∃ t u, Path a c t ∧ RootTrace a inlineRoot (rootWrites a) [] d u ∧
      Stages.StatePair a (.afterSnapshot l.header.s.base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ LineContext a t l (PushEmit.emitted s) count depth ∧
      IndentStack a t a.scratch count l.pos ∧ Inputs t (indentHeld (l.pos-s.base)) ∧
      Inputs t (dedentRangeCode.inputs (i+1) available) ∧ Inputs u (JointRange.inputsV dedentRangeCode (i+1) available) ∧
      Inputs u [("refusal@6753",u32 0),("bad_col@6782",u32 1)] ∧
      Credit a (PushEmit.emitted s).ntok (available-(i+1)) ∧ t.todo=restF ∧ u.todo=restV := by
  have baseF : Inputs c [("s@5117.base",u64 s.base)] := by
    intro nv member; have eq := List.mem_singleton.mp member; subst nv
    exact ctx.current.2.2.2.2.1 _ (by simp [LexState.values])
  have baseV : Inputs d [("s@5117.base",u64 s.base)] := by
    intro nv member; have eq := List.mem_singleton.mp member; subst nv
    rw [←RootPairRead.named pair liveV "s@5117.base" (by simp [Stages.readNames,Stages.coreNames])]
    exact baseF ("s@5117.base",u64 s.base) (by simp)
  have paramsF : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ dedentProtected := by
    simp [LaserFragment.fn_935,paramNames,dedentProtected,tabProtected]
  have paramsV : ∀ n ∈ inlineRoot.params.flatMap paramNames, n ∈ dedentProtected := by
    have same : inlineRoot.params.flatMap paramNames = LaserFragment.fn_935.params.flatMap paramNames := rfl
    rw [same]; exact paramsF
  obtain ⟨p,argsF,pTodo,pFrame,pCallers,pRead,pAgree⟩ := focus_read_path a c dedentCallRoute dedentRangeCode.body restF
    ctx.current.2.1 todoF (agrees_of_inputs baseF) (fun n member => List.mem_append_left _ (paramsF n member))
    (level_lengths_sound ctx.current.1) (by intro state name idx field j value check mem initialized evaluated fetched; contradiction)
    (dedent_arguments_exec s.base restF)
  obtain ⟨q,argsV,qTodo,qFrame,qCallers,qRead,qAgree⟩ := variant_focus_read_path (fetch := fun _ _ _ => .error "no reads") a d dedentCallRoute code.body restV
    liveV todoV (agrees_of_inputs baseV) (fun n member => List.mem_append_left _ (paramsV n member))
    (variant_level_lengths ctx.current.1 pair) (by intro state name idx field j value check mem initialized evaluated fetched; contradiction)
    (by
      have ran := FocusRewrite.execute RootCode.rewrite (CodeContext.inline_homomorphic _)
        (S4Shape.V2.RootJoint.Indentation.focusReadRunV dedentArgsProtected levelLengths (fun _ _ _ => .error "no reads"))
        (focusReadRunV dedentArgsProtected levelLengths (fun _ _ _ => .error "no reads")) (by
          intro env stmt env' run
          obtain ⟨⟨after,out⟩,ran,result⟩ := Hoare.Symbolic.bind_ok.mp run
          cases result
          unfold focusReadRunV
          rw [CoreReadRewrite.execute RootCode.rewrite (CodeContext.inline_homomorphic _) S4Shape.V2.shapeRoot.locals inlineRoot.locals
            CallerDeclarations.root _ _ _ _ _ _ _ ran]
          rfl) levelLengths dedentCallRoute S4Shape.V2.RootJoint.Indentation.Dedent.code.body
        [] _ _ _ (S4Shape.V2.RootJoint.Indentation.Dedent.arguments_execV s.base [])
      have final := FocusAppend.execute (focusReadRunV dedentArgsProtected levelLengths (fun _ _ _ => .error "no reads"))
        levelLengths dedentCallRoute (RootCode.rewrite S4Shape.V2.RootJoint.Indentation.Dedent.code.body) [] restV _ _ _ ran
      simpa only [code,callV,incrementV,dedentArgsProtected,List.map_nil,List.map_cons,CodeContext.task,List.nil_append,List.cons_append] using final)
  have ctx1 := ctx.read_same argsF pRead
    (by simp [dedentArgsProtected,dedentProtected,tabProtected,LexState.values,LexState.names])
    (by simp [carryNames,dedentArgsProtected,dedentProtected,tabProtected])
  have stack1 := read_stack_move pRead stack
  have held1 := read_inputs pRead pFrame held (by simp [indentHeld,dedentArgsProtected,dedentProtected,tabProtected])
  have rangeF1 := read_inputs pRead pFrame rangeF (by simp [dedentRangeCode,RangeCode.inputs,dedentArgsProtected,dedentProtected,tabProtected])
  have rangeV1 := read_inputs qRead qFrame rangeV (by simp [dedentRangeCode,JointRange.inputsV,S4Shape.V2.RootJoint.Indentation.JointRange.inputsV,dedentArgsProtected,dedentProtected,tabProtected])
  have codes1 := read_inputs qRead qFrame codesV (by simp [dedentArgsProtected,dedentProtected])
  have pair1 := pair_of_reads pair liveV argsF argsV pRead qRead (fun n member => List.mem_append_left _ (protected_names member))
  have arguments : Inputs p [("$callArgument244",u32 8),("$callArgument245",u64 s.base),("$callArgument246",u64 s.base),("$callArgument247",u64 1)] := by
    apply inputs_of_agrees pAgree
    simp [dedentArgsEnv,Symbolic.read,Option.toExcept]
  have oneCredit : Credit a s.ntok 1 := ⟨by have := credit.1; omega,credit.2⟩
  obtain ⟨r,v,callF,callV,pair2,ctx2,stack2,readsF,readsV,rTodo,vTodo⟩ :=
    call_replay a p q l s count depth (.stmt dedentIncrement :: restF) (.stmt incrementV :: restV)
      ctx1 stack1 pair1 (Split.live_after liveV argsV.effect) oneCredit arguments pTodo qTodo
  have held2 : Inputs r (indentHeld (l.pos-s.base)) := by
    intro nv member
    rw [readsF nv.1 (by simp only [indentHeld,List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl|rfl|rfl <;> simp)]
    exact held1 nv member
  have rangeF2 : Inputs r (dedentRangeCode.inputs i available) := by
    intro nv member
    rw [readsF nv.1 (by simp only [dedentRangeCode,RangeCode.inputs,List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl|rfl|rfl <;> simp)]
    exact rangeF1 nv member
  have rangeV2 : Inputs v (JointRange.inputsV dedentRangeCode i available) := by
    intro nv member
    rw [readsV nv.1 (by simp only [dedentRangeCode,JointRange.inputsV,S4Shape.V2.RootJoint.Indentation.JointRange.inputsV,S4Shape.V2.RootJoint.Indentation.JointRange.inputsV,List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl|rfl <;> dsimp only <;> decide +kernel) (by simp only [dedentRangeCode,JointRange.inputsV,S4Shape.V2.RootJoint.Indentation.JointRange.inputsV,S4Shape.V2.RootJoint.Indentation.JointRange.inputsV,List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl|rfl <;> simp)]
    exact rangeV1 nv member
  have codes2 : Inputs v [("refusal@6753",u32 0),("bad_col@6782",u32 1)] := by
    intro nv member
    rw [readsV nv.1 (by simp only [List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl|rfl <;> dsimp only <;> decide +kernel) (by simp only [List.mem_cons,List.not_mem_nil,or_false] at member; rcases member with rfl|rfl <;> simp)]
    exact codes1 nv member
  have cursorF : Inputs r [("$rangeCursor243",u64 i)] := by
    intro nv member; have eq := List.mem_singleton.mp member; subst nv
    exact rangeF2 _ (by simp [dedentRangeCode,RangeCode.inputs])
  have cursorV : Inputs v [("$rangeCursor243",u64 i)] := by
    intro nv member; have eq := List.mem_singleton.mp member; subst nv
    exact rangeV2 _ (by simp [dedentRangeCode,JointRange.inputsV,S4Shape.V2.RootJoint.Indentation.JointRange.inputsV])
  obtain ⟨t,incF,tTodo,tFrame,tCallers,tEffect,tAgree⟩ := IndentScan.scalar_path a r dedentIncrement restF
    ctx2.current.2.1 rTodo (agrees_of_inputs cursorF) paramsF (dedent_increment_exec i (by omega))
  obtain ⟨u,incV,uTodo,uFrame,uCallers,uEffect,uAgree⟩ := RootScalarPath.scalar_path a v incrementV restV
    (Split.live_after (Split.live_after liveV argsV.effect) callV.effect) vTodo (agrees_of_inputs cursorV) paramsV (ExtendLocals.core_pure S4Shape.V2.shapeRoot.locals inlineRoot.locals CallerDeclarations.root _ _ _ _ _ _ (increment_execV i (by omega)))
  have pair3 := pair_of_locals pair2 (Split.live_after (Split.live_after liveV argsV.effect) callV.effect) incF incV tEffect uEffect (fun _ member => protected_names member)
  have ctx3 := ctx2.read_same incF (ReadEffect.localUpdate tEffect)
    (by simp [dedentProtected,tabProtected,LexState.values,LexState.names]) (by simp [carryNames,dedentProtected,tabProtected])
  have rangeF3 : Inputs t (dedentRangeCode.inputs (i+1) available) := by
    intro nv member
    simp only [dedentRangeCode,RangeCode.inputs,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl|rfl
    · exact tAgree _ _ (by simp [Symbolic.read,Option.toExcept])
    · exact local_inputs tEffect tFrame (show Inputs r [("$rangeStart241",u64 0)] from by
        intro nv member; have eq := List.mem_singleton.mp member; subst nv; exact rangeF2 _ (by simp [dedentRangeCode,RangeCode.inputs]))
        (by simp [dedentProtected]) _ (by simp)
    · exact local_inputs tEffect tFrame (show Inputs r [("$rangeEnd242",u64 available)] from by
        intro nv member; have eq := List.mem_singleton.mp member; subst nv; exact rangeF2 _ (by simp [dedentRangeCode,RangeCode.inputs]))
        (by simp [dedentProtected]) _ (by simp)
  have rangeV3 : Inputs u (JointRange.inputsV dedentRangeCode (i+1) available) := by
    intro nv member
    simp only [dedentRangeCode,JointRange.inputsV,S4Shape.V2.RootJoint.Indentation.JointRange.inputsV,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl
    · exact uAgree _ _ (by simp [Symbolic.read,Option.toExcept])
    · exact local_inputs uEffect uFrame (show Inputs v [("$rangeEnd242",u64 available)] from by
        intro nv member; have eq := List.mem_singleton.mp member; subst nv; exact rangeV2 _ (by simp [dedentRangeCode,JointRange.inputsV,S4Shape.V2.RootJoint.Indentation.JointRange.inputsV]))
        (by simp [dedentProtected]) _ (by simp)
  have afterCredit : Credit a (PushEmit.emitted s).ntok (available-(i+1)) := by
    refine ⟨?_,credit.2⟩
    have old := credit.1
    change s.ntok+(if s.nref=0 then 1 else 0)+(available-(i+1)) ≤ 2*a.n+1
    split <;> omega
  exact ⟨t,u,argsF.trans (callF.trans incF),argsV.trans (callV.trans incV),pair3,ctx3,
    read_stack_move (ReadEffect.localUpdate tEffect) stack2,
    local_inputs tEffect tFrame held2 (by simp [indentHeld,dedentProtected]),rangeF3,rangeV3,
    local_inputs uEffect uFrame codes2 (by simp [dedentProtected]),afterCredit,tTodo,uTodo⟩

#print axioms body_replay
end SInline.RootIndentation.Dedent
