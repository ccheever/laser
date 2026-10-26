import S4Shape.V2.RootJoint.RefusedFinishSource

-- @ref LLP 0002.003#118-s4-the-route — run the literal post-indentation reset and retain the actual scan-call continuation.
namespace S4Shape.V2.RootJoint.Indentation.RefusedFinish
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open RootMemory RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def seenEnvV (s : LexState) (count finish pos : Nat) : Hoare.CoreRules.Symbolic.Env :=
  ("s@5117.seen",u64 0)::finishEnv s count finish pos 2
def finishEnvV (s : LexState) (count finish pos : Nat) : Hoare.CoreRules.Symbolic.Env :=
  [("s@5117.second",u32 0),("s@5117.first",u32 0)] ++ seenEnvV s count finish pos

@[simp] private theorem declSeen : shapeRoot.locals.find? (fun d => decide (d.name = "s@5117.seen")) =
  some ⟨"s@5117.seen",.int .w64 .unsigned .size,"s@5117"⟩ := rfl
@[simp] private theorem declFirst : shapeRoot.locals.find? (fun d => decide (d.name = "s@5117.first")) =
  some ⟨"s@5117.first",.int .w32 .unsigned .machine,"s@5117"⟩ := rfl
@[simp] private theorem declSecond : shapeRoot.locals.find? (fun d => decide (d.name = "s@5117.second")) =
  some ⟨"s@5117.second",.int .w32 .unsigned .machine,"s@5117"⟩ := rfl

theorem seen_execV (s : LexState) (count finish pos : Nat) :
    Hoare.CoreRules.Symbolic.exec shapeRoot.locals finishProtected noLengths (finishEnv s count finish pos 2) ChangeCode.seenReset =
      .ok (seenEnvV s count finish pos,none) := by
  have code : ChangeCode.seenReset = .seq .skip (.seq (.assign "s@5117.seen" (.lit (u64 0))) .skip) := rfl
  rw [code]
  simp [Hoare.CoreRules.Symbolic.exec,finishProtected,tabProtected,seenEnvV,Ty.accepts,u64,
    Hoare.CoreRules.Symbolic.eval,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem finish_focus_execV (s : LexState) (count finish pos : Nat) (rest : List Task) :
    focusRun (focusReadRunV finishProtected noLengths (fun _ _ _ => .error "no reads")) noLengths
      finishSkipRoute ChangeCode.tail rest (seenEnvV s count finish pos,()) =
      .ok ((finishEnvV s count finish pos,()),.stmt .skip :: .stmt Stages.recovery :: .stmt Stages.advance :: rest) := by
  have tail : ChangeCode.tail = .seq flags (.seq (.seq Indentation.scanConditional Stages.recovery) Stages.advance) := rfl
  have prep : scanPrepV = .seq .skip .skip := rfl
  have args : scanArgsV = .seq .skip .skip := rfl
  have condition : scanCondV = .binary .eq .unsigned (.local "refusal@6753") (.lit (u32 0)) := rfl
  simp [finishSkipRoute,focusRun,focusReadRunV,tail,flags_shape,flagsCode,scan_conditional_shapeV,prep,args,condition,
    execWith,readAtom,Hoare.CoreRules.Symbolic.eval,Hoare.CoreRules.Symbolic.read,finishProtected,tabProtected,
    seenEnvV,finishEnvV,finishEnv,LexState.values,u32,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,
    evalBinary,Value.asBool,instBEqBinOp.beq,BinOp.ctorIdx,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem variant (a : EntryInput) (d : Config) (s : LexState) (count finish pos : Nat) (rest : List Task)
    (live : LiveFrame shapeRoot d)
    (todo : d.todo = .stmt ChangeCode.seenReset :: .stmt ChangeCode.tail :: rest)
    (inputs : Inputs d (finishEnv s count finish pos 2)) :
    ∃ u, VariantPath a shapeRoot (rootWrites a) [] d u ∧ u.frame=d.frame ∧ u.callers=d.callers ∧
      ReadEffect finishProtected d.frame d.state u.state ∧ Agrees u.frame u.state (finishEnvV s count finish pos) ∧
      u.todo = .stmt Stages.recovery :: .stmt Stages.advance :: rest := by
  have paramsV : ∀ name ∈ shapeRoot.params.flatMap paramNames, name ∈ finishProtected := by
    have params : shapeRoot.params.flatMap paramNames = ["n@4773","tok_cap@4807"] := rfl
    rw [params]; simp [finishProtected,tabProtected]
  obtain ⟨p,path1,tail1,frame1,callers1,effect1,agree1⟩ := scalar_path a d ChangeCode.seenReset (.stmt ChangeCode.tail :: rest)
    live todo (agrees_of_inputs inputs) paramsV (seen_execV s count finish pos)
  obtain ⟨u,path2,tail2,frame2,callers2,effect2,agree2⟩ := variant_focus_read_path a p finishSkipRoute ChangeCode.tail rest
    (Split.live_after live path1.effect) tail1 agree1 paramsV (noLengths_sound _ _)
    (by intro state name idx field i value check mem initialized evaluated fetched; contradiction)
    (finish_focus_execV s count finish pos rest)
  have live := Split.live_after (Split.live_after live path1.effect) path2.effect
  have skip : step shapeProgram u = .next {u with todo := .stmt Stages.recovery :: .stmt Stages.advance :: rest} := by
    simp only [step,perform,tail2,performStmt,Pure.pure,Except.pure]
  exact ⟨{u with todo := .stmt Stages.recovery :: .stmt Stages.advance :: rest},
    path1.trans (path2.trans (VariantPath.todoStep a live skip)),frame2.trans frame1,callers2.trans callers1,
    (ReadEffect.localUpdate effect1).trans (by simpa only [frame1] using effect2),agree2,rfl⟩

#print axioms variant
end S4Shape.V2.RootJoint.Indentation.RefusedFinish
