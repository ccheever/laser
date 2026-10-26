import S4Shape.V2.RootJoint.SpaceCertificates

-- @ref LLP 0002.003#118-s4-the-route — pair the whole leading-whitespace loop in the joint cursor induction.
namespace S4Shape.V2.RootJoint.Physical.Space
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootMemory
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def env (finish i : Nat) (tab : Bool) : Symbolic.Env :=
  [("pos@5780",u64 i),("end@5725",u64 finish),("tab@5805",.bool tab)]

structure Inv (a : EntryInput) (memory : Mem) (begin finish : Nat) (previous : Option (List Nat))
    (c d : Config) (i : Nat) : Prop where
  source : Source a c
  live : LiveFrame LaserFragment.fn_935 c
  pair : Stages.StatePair a (.header previous) c d
  snapshot : c.state.mem = memory
  lower : begin ≤ i
  upper : i ≤ finish
  bound : finish ≤ a.n
  inputs : ∃ tab, Inputs c (env finish i tab) ∧ Inputs d (env finish i tab)

theorem Inv.todo (h : Inv a memory begin finish previous c d i) (tasksF tasksV : List Task) :
    Inv a memory begin finish previous {c with todo := tasksF} {d with todo := tasksV} i :=
  ⟨h.source,Split.live_todo h.live _,pair_todo h.pair _ _,h.snapshot,h.lower,h.upper,h.bound,h.inputs⟩

theorem frozen_checks (source : Source a c) (inputs : Inputs c (env finish i tab))
    (bound : i ≤ finish) (cap : finish ≤ a.n) :
    checkClauses c.frame c.state RootPhysical.spaceAnn.invariants = .ok none := by
  have ri := inputs ("pos@5780",u64 i) (by simp [env])
  have rf := inputs ("end@5725",u64 finish) (by simp [env])
  have maximum : a.n ≤ 16777214 := source.1.1.1
  simp (disch := omega) [RootPhysical.spaceAnn,checkClauses,evalBool,eval,ri,rf,source.2,u64,
    unsigned_le,Value.asBool,Width.bits,Nat.mod_eq_of_lt,bound,show a.n+64 < 2^64 from by omega,
    show finish ≤ a.n+64 from by omega,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem variant_checks (source : Source a c) (pair : Stages.StatePair a stage c d)
    (inputs : Inputs d (env finish i tab)) (bound : i ≤ finish) (cap : finish ≤ a.n) :
    checkClauses d.frame d.state ann.invariants = .ok none := by
  have ri := inputs ("pos@5780",u64 i) (by simp [env])
  have rf := inputs ("end@5725",u64 finish) (by simp [env])
  have descriptor := (pair.buffers "b" (by simp)).symm.trans source.2
  have maximum : a.n ≤ 16777214 := source.1.1.1
  simp (disch := omega) [annCode_shape,annCode,checkClauses,evalBool,eval,ri,rf,descriptor,u64,
    unsigned_le,Value.asBool,Width.bits,Nat.mod_eq_of_lt,bound,show a.n+64 < 2^64 from by omega,
    show finish ≤ a.n+64 from by omega,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem frozen_ranks (inputs : Inputs c (env finish i tab)) (bound : i ≤ finish) (cap : finish ≤ 16777214) :
    checkClauses c.frame c.state RootPhysical.spaceAnn.iterationInvariants = .ok none ∧
    checkClauses c.frame c.state RootPhysical.spaceAnn.rankChecks = .ok none ∧
    RootPhysical.spaceAnn.extraRanks = [] ∧ rankSign c.frame RootPhysical.spaceAnn.rank = .ok .unsigned ∧
    eval c.frame c.state RootPhysical.spaceAnn.rank = .ok (u64 (finish-i)) := by
  have ri := inputs ("pos@5780",u64 i) (by simp [env])
  have rf := inputs ("end@5725",u64 finish) (by simp [env])
  simp [RootPhysical.spaceAnn,checkClauses,evalBool,eval,ri,rf,u64,
    safe_size_sub finish i bound (by omega),rankSign,unsigned_sub,ofNat64_sub finish i (by omega) bound,
    Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem variant_ranks (inputs : Inputs d (env finish i tab)) (bound : i ≤ finish) (cap : finish ≤ 16777214) :
    checkClauses d.frame d.state ann.iterationInvariants = .ok none ∧
    checkClauses d.frame d.state ann.rankChecks = .ok none ∧ ann.extraRanks = [] ∧
    rankSign d.frame ann.rank = .ok .unsigned ∧ eval d.frame d.state ann.rank = .ok (u64 (finish-i)) := by
  have ri := inputs ("pos@5780",u64 i) (by simp [env])
  have rf := inputs ("end@5725",u64 finish) (by simp [env])
  simp [annCode_shape,annCode,checkClauses,evalBool,eval,ri,rf,u64,
    safe_size_sub finish i bound (by omega),rankSign,unsigned_sub,ofNat64_sub finish i (by omega) bound,
    Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]

private theorem inputs_after (agree : Symbolic.Agrees c.frame c.state known)
    (cursor : Symbolic.read known "pos@5780" = .ok (u64 i))
    (length : Symbolic.read known "end@5725" = .ok (u64 finish))
    (tabRead : Symbolic.read known "tab@5805" = .ok (.bool tab)) : Inputs c (env finish i tab) := by
  intro nv member
  simp only [env,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl
  · exact agree _ _ cursor
  · exact agree _ _ length
  · exact agree _ _ tabRead

theorem execute (h : Inv a memory begin finish previous c d i)
    (inputsF : Inputs c knownF) (inputsV : Inputs d knownV)
    (execF : RootPhysical.readExec a c.state.mem knownF stmtF = .ok (afterF,.normal))
    (execV : Physical.readExec a c.state.mem knownV stmtV = .ok (afterV,.normal))
    (lookF : ∀ nv ∈ env finish next tab, Symbolic.read afterF nv.1 = .ok nv.2)
    (lookV : ∀ nv ∈ env finish next tab, Symbolic.read afterV nv.1 = .ok nv.2)
    (lower : begin ≤ next) (upper : next ≤ finish) :
    ∃ t u, Checked lexerS3 a stmtF c .normal [] t ∧ Checked shapeProgram a stmtV d .normal [] u ∧
      t.frame = c.frame ∧ u.frame = d.frame ∧
      ReadEffect RootPhysical.keep c.frame c.state t.state ∧ ReadEffect RootPhysical.keep d.frame d.state u.state ∧
      Inv a memory begin finish previous t u next ∧
      Symbolic.Agrees t.frame t.state afterF ∧ Symbolic.Agrees u.frame u.state afterV := by
  obtain ⟨t,checkedF,frameF,readF,agreeF,_⟩ := Symbolic.execControlRead_sound lexerS3 a stmtF c
    h.live.shape h.live.distinct (agrees_of_inputs inputsF) (Scan.source_lengths h.source) (Scan.source_fetch h.source) execF
  obtain ⟨u,checkedV,frameV,readV,agreeV⟩ := variant_read a c d stmtV _ _ h.source h.pair inputsV execV
  have callersF : t.callers = c.callers := by cases checkedF.segment <;> assumption
  have callersV : u.callers = d.callers := by cases checkedV.segment <;> assumption
  exact ⟨t,u,checkedF,checkedV,frameF,frameV,readF,readV,
    ⟨Scan.source_of_read h.source frameF readF,
      RootPhysical.alloc_live h.live frameF callersF (Hoare.AllocReadEffect.of_read readF),
      paired_after_read h.pair frameF frameV callersV readF readV,
      readF.1.2.1.trans h.snapshot,lower,upper,h.bound,
      tab,inputs_of_agrees agreeF lookF,inputs_of_agrees agreeV lookV⟩,agreeF,agreeV⟩

theorem prepare (h : Inv a memory begin finish previous c d i) : ∃ t u,
    Checked lexerS3 a RootPhysical.spacePrep c .normal [] t ∧ Checked shapeProgram a prep d .normal [] u ∧
    t.frame = c.frame ∧ u.frame = d.frame ∧
    ReadEffect RootPhysical.keep c.frame c.state t.state ∧ ReadEffect RootPhysical.keep d.frame d.state u.state ∧
    Inv a memory begin finish previous t u i ∧
    evalBool t.frame t.state RootPhysical.spaceCond = .ok (RootPhysical.Space.test a memory finish i) ∧
    evalBool u.frame u.state cond = .ok (RootPhysical.Space.test a memory finish i) := by
  obtain ⟨tab,inputsF,inputsV⟩ := h.inputs
  have cap : a.n ≤ 16777214 := h.source.1.1.1
  obtain ⟨envF,execF,cursorF,lengthF,tabF,testF⟩ := Frozen.prepare_exec a c.state.mem i finish tab (env finish i tab) cap h.upper h.bound rfl rfl rfl
  obtain ⟨envV,execV,cursorV,lengthV,tabV,testV⟩ := prepare_execV a c.state.mem i finish tab (env finish i tab) cap h.upper h.bound rfl rfl rfl
  have lookupF : ∀ nv ∈ env finish i tab, Symbolic.read envF nv.1 = .ok nv.2 := by
    simpa [env] using And.intro cursorF (And.intro lengthF tabF)
  have lookupV : ∀ nv ∈ env finish i tab, Symbolic.read envV nv.1 = .ok nv.2 := by
    simpa [env] using And.intro cursorV (And.intro lengthV tabV)
  obtain ⟨t,u,checkedF,checkedV,frameF,frameV,readF,readV,after,agreeF,agreeV⟩ := execute h inputsF inputsV execF execV lookupF lookupV h.lower h.upper
  refine ⟨t,u,checkedF,checkedV,frameF,frameV,readF,readV,after,?_,?_⟩
  · unfold evalBool
    rw [Symbolic.eval_sound agreeF (Scan.source_lengths after.source) _ _ testF,h.snapshot]
    rfl
  · unfold evalBool
    rw [Symbolic.eval_sound agreeV (variant_source_lengths after.source after.pair) _ _ testV,h.snapshot]
    rfl

theorem advance (h : Inv a memory begin finish previous c d i)
    (test : RootPhysical.Space.test a memory finish i = true) : i < finish ∧ ∃ t u,
    Checked lexerS3 a RootPhysical.spaceBody c .normal [] t ∧ Checked shapeProgram a body d .normal [] u ∧
    t.frame = c.frame ∧ u.frame = d.frame ∧
    ReadEffect RootPhysical.keep c.frame c.state t.state ∧ ReadEffect RootPhysical.keep d.frame d.state u.state ∧
    Inv a memory begin finish previous t u (i+1) := by
  have inside : i < finish := by
    simp only [RootPhysical.Space.test,Bool.and_eq_true,decide_eq_true_eq] at test
    exact test.1
  obtain ⟨tab,inputsF,inputsV⟩ := h.inputs
  have cap : a.n ≤ 16777214 := h.source.1.1.1
  obtain ⟨envF,execF,cursorF,lengthF,tabF⟩ := Frozen.body_execF a c.state.mem i finish tab (env finish i tab) cap inside h.bound rfl rfl rfl
  obtain ⟨envV,execV,cursorV,lengthV,tabV⟩ := body_execV a c.state.mem i finish tab (env finish i tab) cap inside h.bound rfl rfl rfl
  have lookupF : ∀ nv ∈ env finish (i+1) (tabAfter a c.state.mem i tab), Symbolic.read envF nv.1 = .ok nv.2 := by
    simpa [env] using And.intro cursorF (And.intro lengthF tabF)
  have lookupV : ∀ nv ∈ env finish (i+1) (tabAfter a c.state.mem i tab), Symbolic.read envV nv.1 = .ok nv.2 := by
    simpa [env] using And.intro cursorV (And.intro lengthV tabV)
  obtain ⟨t,u,checkedF,checkedV,frameF,frameV,readF,readV,after,_,_⟩ := execute h inputsF inputsV execF execV lookupF lookupV
    (by have := h.lower; omega) (by omega)
  exact ⟨inside,t,u,checkedF,checkedV,frameF,frameV,readF,readV,after⟩

theorem search (h : Inv a memory begin finish previous c d cursor) :
    ∃ t u pos, Checked lexerS3 a RootPhysical.spaceLoop c .normal [] t ∧ Checked shapeProgram a spaceLoop d .normal [] u ∧
      ReadPaths a {c with todo := .stmt RootPhysical.spaceLoop :: c.todo} {d with todo := .stmt spaceLoop :: d.todo} t u ∧
      Inv a memory begin finish previous t u pos ∧ RootPhysical.Space.test a memory finish pos = false ∧
      t.todo = c.todo ∧ u.todo = d.todo := by
  have cap : finish ≤ 16777214 := Nat.le_trans h.bound h.source.1.1.1
  obtain ⟨t,u,pos,path,inv,stopped,tailF,tailV⟩ := cursor_loop a _ _ _ _ _ _ _ _ finish (by omega) (RootPhysical.Space.test a memory finish)
    (Inv a memory begin finish previous) (fun _ _ _ _ _ inv => inv.todo _ _)
    (fun _ _ _ inv => by
      obtain ⟨tab,f,v⟩ := inv.inputs
      exact ⟨frozen_checks inv.source f inv.upper inv.bound,variant_checks inv.source inv.pair v inv.upper inv.bound⟩)
    (fun _ _ _ inv => prepare inv)
    (fun _ _ _ inv => by
      obtain ⟨tab,f,v⟩ := inv.inputs
      exact ⟨frozen_ranks f inv.upper cap,variant_ranks v inv.upper cap⟩)
    (fun _ _ _ inv selected => advance inv selected) c d cursor none h.upper h (Or.inl rfl)
  have checkedF := checked_while_from_path lexerS3 a c RootPhysical.spaceCond path.frozen tailF
  have checkedV : Checked shapeProgram a spaceLoop d .normal [] u := by
    rw [shape]
    exact checked_while_from_path shapeProgram a d cond path.variant tailV
  have startF := ReadPath.todoStep lexerS3 a RootPhysical.keep {c with todo := .stmt RootPhysical.spaceLoop :: c.todo}
    (step_while lexerS3 c RootPhysical.spacePrep RootPhysical.spaceBody RootPhysical.spaceCond RootPhysical.spaceAnn)
  have startV : ReadPath shapeProgram a RootPhysical.keep {d with todo := .stmt spaceLoop :: d.todo}
      {d with todo := .loopHead prep cond ann body none :: d.todo} := by
    rw [shape]
    exact ReadPath.todoStep shapeProgram a RootPhysical.keep _ (step_while shapeProgram d prep body cond ann)
  exact ⟨t,u,pos,checkedF,checkedV,⟨startF.trans path.frozen,startV.trans path.variant⟩,inv,stopped,tailF,tailV⟩

#print axioms search
end S4Shape.V2.RootJoint.Physical.Space
