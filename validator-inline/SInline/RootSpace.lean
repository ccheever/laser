import SInline.RootNormal
import S4Shape.V2.RootJoint.SpaceSearch

-- @ref LLP 0002.003#118-s4-the-route — reuse the original whitespace-search joint invariant with real inline-program cursor-loop execution.
namespace SInline.RootSpace
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Physical S4Shape.V2.RootJoint.Physical.Space
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 structure Inv (a : EntryInput) (memory : Mem) (begin finish : Nat) (previous : Option (List Nat))
    (c d : Config) (i : Nat) : Prop where
   logical : S4Shape.V2.RootJoint.Physical.Space.Inv a memory begin finish previous c
     (Projection.config S4Shape.V2.shapeRoot.locals.length d) i
   live : LiveFrame inlineRoot d

 theorem Inv.todo (h : Inv a memory begin finish previous c d i) (tasksF tasksV : List Task) :
    Inv a memory begin finish previous {c with todo := tasksF} {d with todo := tasksV} i :=
   ⟨h.logical.todo tasksF tasksV,Split.live_todo h.live _⟩

 theorem projected_inputs (live : LiveFrame inlineRoot d) (inputs : Inputs d (env finish i tab)) :
    Inputs (Projection.config S4Shape.V2.shapeRoot.locals.length d) (env finish i tab) := by
   intro nv member
   simp only [env,List.mem_cons,List.not_mem_nil,or_false] at member
   rcases member with rfl | rfl | rfl
   all_goals apply Eq.trans (Projection.named_read S4Shape.V2.shapeRoot inlineRoot d root_original_locals live.shape _
     (by dsimp only; decide +kernel))
   all_goals exact inputs _ (by simp [env])

 theorem Inv.inputs (h : Inv a memory begin finish previous c d i) :
    ∃ tab, Inputs c (env finish i tab) ∧ Inputs d (env finish i tab) := by
   obtain ⟨tab,f,v⟩ := h.logical.inputs
   exact ⟨tab,f,RootRead.inputs v⟩

 theorem checks (h : Inv a memory begin finish previous c d i) (inputs : Inputs d (env finish i tab)) :
    checkClauses d.frame d.state ann.invariants = .ok none :=
   CodeContext.clauses_same (ProjectionObservations.plain_reads _ _ _) (fun _ => .refl _) _ _
     (variant_checks h.logical.source h.logical.pair (projected_inputs h.live inputs) h.logical.upper h.logical.bound)

 theorem execute (h : Inv a memory begin finish previous c d i)
    (inputsF : Inputs c knownF) (inputsV : Inputs d knownV)
    (execF : RootPhysical.readExec a c.state.mem knownF stmtF = .ok (afterF,.normal))
    (execV : Physical.readExec a c.state.mem knownV stmtV = .ok (afterV,.normal))
    (lookF : ∀ nv ∈ env finish next tab, Symbolic.read afterF nv.1 = .ok nv.2)
    (lookV : ∀ nv ∈ env finish next tab, Symbolic.read afterV nv.1 = .ok nv.2)
    (lower : begin ≤ next) (upper : next ≤ finish) :
    ∃ t u, Checked lexerS3 a stmtF c .normal [] t ∧ Checked inlineProgram a stmtV d .normal [] u ∧
      t.frame = c.frame ∧ u.frame = d.frame ∧
      ReadEffect RootPhysical.keep c.frame c.state t.state ∧ ReadEffect RootPhysical.keep d.frame d.state u.state ∧
      Inv a memory begin finish previous t u next ∧
      Symbolic.Agrees t.frame t.state afterF ∧ Symbolic.Agrees u.frame u.state afterV := by
  obtain ⟨t,checkedF,frameF,readF,agreeF,_⟩ := Symbolic.execControlRead_sound lexerS3 a stmtF c
    h.logical.live.shape h.logical.live.distinct (agrees_of_inputs inputsF)
    (Scan.source_lengths h.logical.source) (Scan.source_fetch h.logical.source) execF
  obtain ⟨u,checkedV,frameV,readV,agreeV⟩ := RootRead.execute a c d stmtV _ _ h.logical.source h.logical.pair h.live inputsV execV
  have callersF : t.callers = c.callers := by cases checkedF.segment <;> assumption
  have callersV : u.callers = d.callers := by cases checkedV.segment <;> assumption
  have liveV := RootPhysical.alloc_live h.live frameV callersV (Hoare.AllocReadEffect.of_read readV)
  exact ⟨t,u,checkedF,checkedV,frameF,frameV,readF,readV,
    ⟨⟨Scan.source_of_read h.logical.source frameF readF,
      RootPhysical.alloc_live h.logical.live frameF callersF (Hoare.AllocReadEffect.of_read readF),
      RootRead.paired_after_read h.logical.pair h.live frameF frameV callersV readF readV,
      readF.1.2.1.trans h.logical.snapshot,lower,upper,h.logical.bound,
      tab,inputs_of_agrees agreeF lookF,projected_inputs liveV (inputs_of_agrees agreeV lookV)⟩,liveV⟩,agreeF,agreeV⟩

 theorem prepare (h : Inv a memory begin finish previous c d i) : ∃ t u,
    Checked lexerS3 a RootPhysical.spacePrep c .normal [] t ∧ Checked inlineProgram a prep d .normal [] u ∧
    t.frame = c.frame ∧ u.frame = d.frame ∧
    ReadEffect RootPhysical.keep c.frame c.state t.state ∧ ReadEffect RootPhysical.keep d.frame d.state u.state ∧
    Inv a memory begin finish previous t u i ∧
    evalBool t.frame t.state RootPhysical.spaceCond = .ok (RootPhysical.Space.test a memory finish i) ∧
    evalBool u.frame u.state cond = .ok (RootPhysical.Space.test a memory finish i) := by
  obtain ⟨tab,inputsF,inputsV⟩ := h.inputs
  have cap : a.n ≤ 16777214 := h.logical.source.1.1.1
  obtain ⟨envF,execF,cursorF,lengthF,tabF,testF⟩ := S4Shape.V2.RootJoint.Physical.Space.Frozen.prepare_exec a c.state.mem i finish tab
    (env finish i tab) cap h.logical.upper h.logical.bound rfl rfl rfl
  obtain ⟨envV,execV,cursorV,lengthV,tabV,testV⟩ := prepare_execV a c.state.mem i finish tab
    (env finish i tab) cap h.logical.upper h.logical.bound rfl rfl rfl
  have lookupF : ∀ nv ∈ env finish i tab, Symbolic.read envF nv.1 = .ok nv.2 := by
    simpa [env] using And.intro cursorF (And.intro lengthF tabF)
  have lookupV : ∀ nv ∈ env finish i tab, Symbolic.read envV nv.1 = .ok nv.2 := by
    simpa [env] using And.intro cursorV (And.intro lengthV tabV)
  obtain ⟨t,u,checkedF,checkedV,frameF,frameV,readF,readV,after,agreeF,agreeV⟩ := execute h inputsF inputsV execF execV
    lookupF lookupV h.logical.lower h.logical.upper
  refine ⟨t,u,checkedF,checkedV,frameF,frameV,readF,readV,after,?_,?_⟩
  · unfold evalBool
    rw [Symbolic.eval_sound agreeF (Scan.source_lengths after.logical.source) _ _ testF,h.logical.snapshot]
    rfl
  · unfold evalBool
    rw [Symbolic.eval_sound agreeV (RootRead.source_lengths after.logical.source after.logical.pair) _ _ testV,h.logical.snapshot]
    rfl

 theorem advance (h : Inv a memory begin finish previous c d i)
    (test : RootPhysical.Space.test a memory finish i = true) : i < finish ∧ ∃ t u,
    Checked lexerS3 a RootPhysical.spaceBody c .normal [] t ∧ Checked inlineProgram a body d .normal [] u ∧
    t.frame = c.frame ∧ u.frame = d.frame ∧
    ReadEffect RootPhysical.keep c.frame c.state t.state ∧ ReadEffect RootPhysical.keep d.frame d.state u.state ∧
    Inv a memory begin finish previous t u (i+1) := by
  have inside : i < finish := by
    simp only [RootPhysical.Space.test,Bool.and_eq_true,decide_eq_true_eq] at test
    exact test.1
  obtain ⟨tab,inputsF,inputsV⟩ := h.inputs
  have cap : a.n ≤ 16777214 := h.logical.source.1.1.1
  obtain ⟨envF,execF,cursorF,lengthF,tabF⟩ := S4Shape.V2.RootJoint.Physical.Space.Frozen.body_execF a c.state.mem i finish tab
    (env finish i tab) cap inside h.logical.bound rfl rfl rfl
  obtain ⟨envV,execV,cursorV,lengthV,tabV⟩ := body_execV a c.state.mem i finish tab
    (env finish i tab) cap inside h.logical.bound rfl rfl rfl
  have lookupF : ∀ nv ∈ env finish (i+1) (tabAfter a c.state.mem i tab), Symbolic.read envF nv.1 = .ok nv.2 := by
    simpa [env] using And.intro cursorF (And.intro lengthF tabF)
  have lookupV : ∀ nv ∈ env finish (i+1) (tabAfter a c.state.mem i tab), Symbolic.read envV nv.1 = .ok nv.2 := by
    simpa [env] using And.intro cursorV (And.intro lengthV tabV)
  obtain ⟨t,u,checkedF,checkedV,frameF,frameV,readF,readV,after,_,_⟩ := execute h inputsF inputsV execF execV
    lookupF lookupV (by have := h.logical.lower; omega) (by omega)
  exact ⟨inside,t,u,checkedF,checkedV,frameF,frameV,readF,readV,after⟩

 theorem search (h : Inv a memory begin finish previous c d cursor) :
    ∃ t u pos, Checked lexerS3 a RootPhysical.spaceLoop c .normal [] t ∧ Checked inlineProgram a spaceLoop d .normal [] u ∧
      CursorLoop.ReadPaths inlineProgram a {c with todo := .stmt RootPhysical.spaceLoop::c.todo} {d with todo := .stmt spaceLoop::d.todo} t u ∧
      Inv a memory begin finish previous t u pos ∧ RootPhysical.Space.test a memory finish pos = false ∧
      t.todo = c.todo ∧ u.todo = d.todo := by
  have cap : finish ≤ 16777214 := Nat.le_trans h.logical.bound h.logical.source.1.1.1
  obtain ⟨t,u,pos,path,inv,stopped,tailF,tailV⟩ := CursorLoop.cursor_loop inlineProgram a _ _ _ _ _ _ _ _ finish (by omega)
    (RootPhysical.Space.test a memory finish) (Inv a memory begin finish previous) (fun _ _ _ _ _ inv => inv.todo _ _)
    (fun _ _ _ inv => by
      obtain ⟨tab,f,v⟩ := inv.inputs
      exact ⟨frozen_checks inv.logical.source f inv.logical.upper inv.logical.bound,checks inv v⟩)
    (fun _ _ _ inv => prepare inv)
    (fun _ _ _ inv => by
      obtain ⟨tab,f,v⟩ := inv.inputs
      exact ⟨frozen_ranks f inv.logical.upper cap,variant_ranks v inv.logical.upper cap⟩)
    (fun _ _ _ inv selected => advance inv selected) c d cursor none h.logical.upper h (Or.inl rfl)
  have checkedF := checked_while_from_path lexerS3 a c RootPhysical.spaceCond path.frozen tailF
  have checkedV : Checked inlineProgram a spaceLoop d .normal [] u := by
    rw [S4Shape.V2.RootJoint.Physical.Space.shape]
    exact checked_while_from_path inlineProgram a d cond path.variant tailV
  have startF := ReadPath.todoStep lexerS3 a RootPhysical.keep {c with todo := .stmt RootPhysical.spaceLoop::c.todo}
    (step_while lexerS3 c RootPhysical.spacePrep RootPhysical.spaceBody RootPhysical.spaceCond RootPhysical.spaceAnn)
  have startV : ReadPath inlineProgram a RootPhysical.keep {d with todo := .stmt spaceLoop::d.todo}
      {d with todo := .loopHead prep cond ann body none::d.todo} := by
    rw [S4Shape.V2.RootJoint.Physical.Space.shape]
    exact ReadPath.todoStep inlineProgram a RootPhysical.keep _ (step_while inlineProgram d prep body cond ann)
  exact ⟨t,u,pos,checkedF,checkedV,⟨startF.trans path.frozen,startV.trans path.variant⟩,inv,stopped,tailF,tailV⟩

#print axioms search
end SInline.RootSpace
