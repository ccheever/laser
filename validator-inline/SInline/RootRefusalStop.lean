import SInline.RootRefusalBreak

-- @ref LLP 0002.003#118-s4-the-route — select and compose both concrete refusal exits after the shared restoration and record writes.
namespace SInline.RootRefusal.Stop
open S4Shape.V2.RootJoint.Refusal.Stop
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Refusal RootSplit RootSplit.Recovery RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem prepF (i : Nat) (env : Hoare.CoreRules.Symbolic.Env)
    (read : Hoare.CoreRules.Symbolic.read env "s@5117.nref" = .ok (u64 i)) :
    Hoare.CoreRules.Symbolic.exec LaserFragment.fn_935.locals Structural.keep Hoare.CoreRules.Symbolic.noLengths env Recovery.stopPrep =
      .ok (stopEnv i env,none) := by
  rw [Recovery.stopPrep_shape]
  simp [Hoare.CoreRules.Symbolic.exec,Hoare.CoreRules.Symbolic.eval,Hoare.CoreRules.Symbolic.read_cons,read,
    Structural.keep,decl_equalityLeft295,decl_equalityRight296,stopEnv,u64,Ty.accepts,Width.bits,
    BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem prepV (env : Hoare.CoreRules.Symbolic.Env) :
    Hoare.CoreRules.Symbolic.exec S4Shape.V2.shapeRoot.locals Structural.keep Hoare.CoreRules.Symbolic.noLengths env Refusal.stopPrep =
      .ok (env,none) := rfl

theorem replay (a : EntryInput) (origin c d : Config) (l : Line) (s : LexState)
    (old depth code badCol : Nat) (scanned : ScannedReady a origin l s old depth code badCol) (nonzero : code ≠ 0)
    (ready : RecoveredReady a c s l.header.count depth l.next code badCol)
    (liveV : LiveFrame inlineRoot d)
    (pair : Stages.StatePair a (.recovery l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (todoF : c.todo = .stmt Recovery.stopPart :: .stmt advance :: marker l.header.s.base a.n)
    (todoV : d.todo = .stmt Refusal.stopPart :: .stmt RootSuccessCode.advance :: RootCode.marker l.header.s.base a.n) :
    ∃ t u, Nonempty (RootCheckpoints.Chunk a c d t u) ∧ RootCheckpoints.To a Stages.HeaderOrExit t u := by
  let env := commonEnv a (refusalState s depth) l.header.count l.header.count depth l.next code badCol
  let restF := .stmt advance :: marker l.header.s.base a.n
  let restV := .stmt RootSuccessCode.advance :: RootCode.marker l.header.s.base a.n
  have inputsV := common_variant pair ready.reads
  obtain ⟨p,q,h,g,e,f,paired,k,j,agreeF,agreeV,localF,localV⟩ :=
    RootScalarLocal.block (stage := .recovery l.header.s.base) (target := .recovery l.header.s.base) a
      {c with todo := .branch Recovery.stopTest Recovery.stopBody .skip :: restF}
      {d with todo := .branch Refusal.stopTest Refusal.stopBody .skip :: restV}
      Recovery.stopPrep Refusal.stopPrep env env _ _ Structural.keep
      (by intro name member; exact Or.inr ⟨AttributeStep.recovery_names name member,member⟩)
      (by have params : LaserFragment.fn_935.params.flatMap paramNames = ["n@4773","tok_cap@4807"] := rfl
          rw [params]; simp [Structural.keep]) (Split.live_todo ready.current.2.1 _) (AttributeStep.pair_todo pair _ _) (Split.live_todo liveV _)
      (agrees_of_inputs ready.reads) (agrees_of_inputs inputsV)
      (prepF (s.nref+1) env (by simp [env,commonEnv,refusalState,depthState,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept]))
      (prepV env)
  have pReady := ready.local e.1 e.2.1 localF (CopyControl.common_after ready.reads k)
  have bound : s.nref+1 ≤ 20 := ready.current.2.2.2.1.2.1
  have testedF : evalBool p.frame p.state Recovery.stopTest = .ok (decide (s.nref+1=20)) := stop_condition agreeF bound
  have exprV : Refusal.stopTest = .binary .eq .unsigned (.local "s@5117.nref") (.lit (u64 20)) := rfl
  have symbolicV : Hoare.CoreRules.Symbolic.eval env Hoare.CoreRules.Symbolic.noLengths Refusal.stopTest = .ok (.bool (decide (s.nref+1=20))) := by
    rw [exprV]
    simp [env,commonEnv,refusalState,depthState,LexState.values,Hoare.CoreRules.Symbolic.eval,Hoare.CoreRules.Symbolic.read,
      u64,Hoare.CoreRules.unsigned_eq,Hoare.CoreRules.bits_beq,Width.bits,BitVec.toNat_ofNat,
      Nat.mod_eq_of_lt (show s.nref+1 < 2^64 by omega),Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have testedV : evalBool q.frame q.state Refusal.stopTest = .ok (decide (s.nref+1=20)) := by
    unfold evalBool
    rw [Hoare.CoreRules.Symbolic.eval_sound agreeV (Hoare.CoreRules.Symbolic.noLengths_sound _ _) _ _ symbolicV]
    rfl
  have shapeF : Recovery.stopPart = .ite Recovery.stopPrep Recovery.stopTest Recovery.stopBody .skip := rfl
  have shapeV : Refusal.stopPart = .ite Refusal.stopPrep Refusal.stopTest Refusal.stopBody .skip := rfl
  have firstF : step lexerS3 c = .next {c with todo := .stmt Recovery.stopPrep :: .branch Recovery.stopTest Recovery.stopBody .skip :: restF} := by
    simp only [step,perform,todoF,shapeF,performStmt,Pure.pure,Except.pure]; rfl
  have firstV : step inlineProgram d = .next {d with todo := .stmt Refusal.stopPrep :: .branch Refusal.stopTest Refusal.stopBody .skip :: restV} := by
    simp only [step,perform,todoV,shapeV,performStmt,Pure.pure,Except.pure]; rfl
  by_cases twenty : s.nref+1=20
  · let cf := {p with todo := .stmt Recovery.stopBody :: restF}
    let dv := {q with todo := .stmt Refusal.stopBody :: restV}
    have branchF : step lexerS3 p = .next cf := by simp only [step,perform,normal_todo h,testedF,twenty,decide_true,cf]; rfl
    have branchV : step inlineProgram q = .next dv := by simp only [step,perform,normal_todo g,testedV,twenty,decide_true,dv]; rfl
    obtain ⟨t,u,⟨chunk⟩,after⟩ := break_replay a origin cf dv l s old depth code badCol scanned nonzero twenty
      (pReady.todo _) (Split.live_todo (Split.live_after (Split.live_todo liveV _) f) _) (AttributeStep.pair_todo paired _ _) rfl rfl
    exact ⟨t,u,⟨⟨h.count+2+chunk.count,by have := chunk.positive; omega,
      ((Steps.cons firstF h.segment.path).trans (.single branchF)).trans chunk.frozen,
      (⟨g.count+2,(Steps.cons firstV g.segment.path).trans (.single branchV),CallLockstep.effect_bytes (f.weaken (fun _ h => h.elim))⟩ : RootPath.Prefix (rootWrites a) d dv).trans chunk.variant⟩⟩,after⟩
  · let cf := {p with todo := restF}
    let dv := {q with todo := restV}
    have branchF : step lexerS3 p = .next {p with todo := .stmt .skip :: restF} := by
      simp only [step,perform,normal_todo h,testedF,twenty,decide_false]; rfl
    have branchV : step inlineProgram q = .next {q with todo := .stmt .skip :: restV} := by
      simp only [step,perform,normal_todo g,testedV,twenty,decide_false]; rfl
    have skipF : step lexerS3 {p with todo := .stmt .skip :: restF} = .next cf := rfl
    have skipV : step inlineProgram {q with todo := .stmt .skip :: restV} = .next dv := rfl
    have nextRead : Inputs cf [("next@5638",u64 l.next),("consumed@5293",u64 a.n)] := by
      intro nv member
      apply pReady.reads nv
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl|rfl <;> simp [commonEnv]
    obtain ⟨t,u,⟨chunk⟩,after⟩ := advance_replay a origin cf dv l s l.header.count depth badCol scanned nonzero (by omega)
      (current_todo pReady.current _) pReady.stack rfl (Split.live_todo (Split.live_after (Split.live_todo liveV _) f) _) (AttributeStep.pair_todo paired _ _) nextRead rfl rfl
    exact ⟨t,u,⟨⟨h.count+3+chunk.count,by have := chunk.positive; omega,
      ((Steps.cons firstF h.segment.path).trans (Steps.cons branchF (.single skipF))).trans chunk.frozen,
      (⟨g.count+3,(Steps.cons firstV g.segment.path).trans (Steps.cons branchV (.single skipV)),CallLockstep.effect_bytes (f.weaken (fun _ h => h.elim))⟩ : RootPath.Prefix (rootWrites a) d dv).trans chunk.variant⟩⟩,after⟩

#print axioms replay
end SInline.RootRefusal.Stop
