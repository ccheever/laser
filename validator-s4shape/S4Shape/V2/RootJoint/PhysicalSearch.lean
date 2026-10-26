import S4Shape.V2.RootJoint.PhysicalControl

-- @ref LLP 0002.003#118-s4-the-route — pair every newline-search iteration, including checked source loads and the exact first stop.
namespace S4Shape.V2.RootJoint.Physical
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootMemory
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def cursorEnv (a : EntryInput) (i : Nat) : Symbolic.Env :=
  [("physical_end@5453",u64 i),("n@4773",u64 a.n)]

structure SearchInv (a : EntryInput) (memory : Mem) (begin : Nat) (previous : Option (List Nat))
    (c d : Config) (i : Nat) : Prop where
  source : Source a c
  live : LiveFrame LaserFragment.fn_935 c
  pair : Stages.StatePair a (.header previous) c d
  snapshot : c.state.mem = memory
  lower : begin ≤ i
  upper : i ≤ a.n
  readsF : Inputs c (cursorEnv a i)
  readsV : Inputs d (cursorEnv a i)

theorem SearchInv.todo (h : SearchInv a memory begin previous c d i) (tasksF tasksV : List Task) :
    SearchInv a memory begin previous {c with todo := tasksF} {d with todo := tasksV} i :=
  ⟨h.source,Split.live_todo h.live _,
    ⟨h.pair.memory,h.pair.buffers,Split.live_todo h.pair.live _,h.pair.callers,h.pair.reads,h.pair.bufferDistinct⟩,
    h.snapshot,h.lower,h.upper,h.readsF,h.readsV⟩

theorem frozen_checks (source : Source a c) (inputs : Inputs c (cursorEnv a i)) (bound : i ≤ a.n) :
    checkClauses c.frame c.state RootPhysical.physicalAnn.invariants = .ok none := by
  have ri := inputs ("physical_end@5453",u64 i) (by simp [cursorEnv])
  have rn := inputs ("n@4773",u64 a.n) (by simp [cursorEnv])
  have hn : a.n ≤ 16777214 := source.1.1.1
  simp (disch := omega) [RootPhysical.physicalAnn,checkClauses,evalBool,eval,ri,rn,source.2,u64,
    unsigned_le,Value.asBool,Width.bits,Nat.mod_eq_of_lt,bound,
    show a.n ≤ a.n+64 from by omega,show a.n+64 < 2^64 from by omega,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem variant_checks (source : Source a c) (pair : Stages.StatePair a stage c d)
    (inputs : Inputs d (cursorEnv a i)) (bound : i ≤ a.n) :
    checkClauses d.frame d.state physicalAnn.invariants = .ok none := by
  have ri := inputs ("physical_end@5453",u64 i) (by simp [cursorEnv])
  have rn := inputs ("n@4773",u64 a.n) (by simp [cursorEnv])
  have descriptor := (pair.buffers "b" (by simp)).symm.trans source.2
  have hn : a.n ≤ 16777214 := source.1.1.1
  simp (disch := omega) [ann_shape,annCode,checkClauses,evalBool,eval,ri,rn,descriptor,u64,
    unsigned_le,Value.asBool,Width.bits,Nat.mod_eq_of_lt,bound,
    show a.n ≤ a.n+64 from by omega,show a.n+64 < 2^64 from by omega,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem frozen_ranks (inputs : Inputs c (cursorEnv a i)) (bound : i ≤ a.n) (cap : a.n ≤ 16777214) :
    checkClauses c.frame c.state RootPhysical.physicalAnn.iterationInvariants = .ok none ∧
    checkClauses c.frame c.state RootPhysical.physicalAnn.rankChecks = .ok none ∧
    RootPhysical.physicalAnn.extraRanks = [] ∧ rankSign c.frame RootPhysical.physicalAnn.rank = .ok .unsigned ∧
    eval c.frame c.state RootPhysical.physicalAnn.rank = .ok (u64 (a.n-i)) := by
  have ri := inputs ("physical_end@5453",u64 i) (by simp [cursorEnv])
  have rn := inputs ("n@4773",u64 a.n) (by simp [cursorEnv])
  simp [RootPhysical.physicalAnn,checkClauses,evalBool,eval,ri,rn,u64,
    safe_size_sub a.n i bound (by omega),rankSign,unsigned_sub,ofNat64_sub a.n i (by omega) bound,
    Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem variant_ranks (inputs : Inputs d (cursorEnv a i)) (bound : i ≤ a.n) (cap : a.n ≤ 16777214) :
    checkClauses d.frame d.state physicalAnn.iterationInvariants = .ok none ∧
    checkClauses d.frame d.state physicalAnn.rankChecks = .ok none ∧ physicalAnn.extraRanks = [] ∧
    rankSign d.frame physicalAnn.rank = .ok .unsigned ∧ eval d.frame d.state physicalAnn.rank = .ok (u64 (a.n-i)) := by
  have ri := inputs ("physical_end@5453",u64 i) (by simp [cursorEnv])
  have rn := inputs ("n@4773",u64 a.n) (by simp [cursorEnv])
  simp [ann_shape,annCode,checkClauses,evalBool,eval,ri,rn,u64,
    safe_size_sub a.n i bound (by omega),rankSign,unsigned_sub,ofNat64_sub a.n i (by omega) bound,
    Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]

private theorem inputs_after (agree : Symbolic.Agrees c.frame c.state env)
    (cursor : Symbolic.read env "physical_end@5453" = .ok (u64 i))
    (length : Symbolic.read env "n@4773" = .ok (u64 a.n)) : Inputs c (cursorEnv a i) := by
  intro nv member
  simp only [cursorEnv,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl
  · exact agree _ _ cursor
  · exact agree _ _ length

theorem prepare (h : SearchInv a memory begin previous c d i) : ∃ t u,
    Checked lexerS3 a RootPhysical.physicalPrep c .normal [] t ∧ Checked shapeProgram a physicalPrep d .normal [] u ∧
    t.frame = c.frame ∧ u.frame = d.frame ∧
    ReadEffect RootPhysical.keep c.frame c.state t.state ∧ ReadEffect RootPhysical.keep d.frame d.state u.state ∧
    SearchInv a memory begin previous t u i ∧
    evalBool t.frame t.state RootPhysical.physicalCond = .ok (RootPhysical.physicalTest a memory i) ∧
    evalBool u.frame u.state physicalCond = .ok (RootPhysical.physicalTest a memory i) := by
  have cap : a.n ≤ 16777214 := h.source.1.1.1
  obtain ⟨envF,execF,cursorF,lengthF,testF⟩ := Frozen.prepare_exec a c.state.mem i (cursorEnv a i) cap h.upper rfl rfl
  obtain ⟨envV,execV,cursorV,lengthV,testV⟩ := physical_prepare_exec a c.state.mem i (cursorEnv a i) cap h.upper rfl rfl
  obtain ⟨t,checkedF,frameF,readF,agreeF,_⟩ := Symbolic.execControlRead_sound lexerS3 a RootPhysical.physicalPrep c
    h.live.shape h.live.distinct (agrees_of_inputs h.readsF) (Scan.source_lengths h.source) (Scan.source_fetch h.source) execF
  obtain ⟨u,checkedV,frameV,readV,agreeV⟩ := variant_read a c d physicalPrep _ _ h.source h.pair h.readsV execV
  have source := Scan.source_of_read h.source frameF readF
  have callersF : t.callers = c.callers := by cases checkedF.segment <;> assumption
  have callersV : u.callers = d.callers := by cases checkedV.segment <;> assumption
  have pair := paired_after_read h.pair frameF frameV callersV readF readV
  refine ⟨t,u,checkedF,checkedV,frameF,frameV,readF,readV,
    ⟨source,RootPhysical.alloc_live h.live frameF callersF (Hoare.AllocReadEffect.of_read readF),pair,
      readF.1.2.1.trans h.snapshot,h.lower,h.upper,inputs_after agreeF cursorF lengthF,inputs_after agreeV cursorV lengthV⟩,?_,?_⟩
  · unfold evalBool
    rw [Symbolic.eval_sound agreeF (Scan.source_lengths source) _ _ testF,h.snapshot]
    rfl
  · unfold evalBool
    rw [Symbolic.eval_sound agreeV (variant_source_lengths source pair) _ _ testV,h.snapshot]
    rfl

theorem advance (h : SearchInv a memory begin previous c d i)
    (test : RootPhysical.physicalTest a memory i = true) : i < a.n ∧ ∃ t u,
    Checked lexerS3 a RootPhysical.physicalBody c .normal [] t ∧ Checked shapeProgram a physicalBody d .normal [] u ∧
    t.frame = c.frame ∧ u.frame = d.frame ∧
    ReadEffect RootPhysical.keep c.frame c.state t.state ∧ ReadEffect RootPhysical.keep d.frame d.state u.state ∧
    SearchInv a memory begin previous t u (i+1) := by
  have inside : i < a.n := by
    simp only [RootPhysical.physicalTest,Bool.and_eq_true,decide_eq_true_eq] at test
    exact test.1
  have cap : a.n ≤ 16777214 := h.source.1.1.1
  obtain ⟨envF,execF,cursorF,lengthF⟩ := Frozen.advance_exec a c.state.mem i (cursorEnv a i) cap inside rfl rfl
  obtain ⟨envV,execV,cursorV,lengthV⟩ := physical_advance_exec a c.state.mem i (cursorEnv a i) cap inside rfl rfl
  obtain ⟨t,checkedF,frameF,readF,agreeF,_⟩ := Symbolic.execControlRead_sound lexerS3 a RootPhysical.physicalBody c
    h.live.shape h.live.distinct (agrees_of_inputs h.readsF) (Scan.source_lengths h.source) (Scan.source_fetch h.source) execF
  obtain ⟨u,checkedV,frameV,readV,agreeV⟩ := variant_read a c d physicalBody _ _ h.source h.pair h.readsV execV
  have callersF : t.callers = c.callers := by cases checkedF.segment <;> assumption
  have callersV : u.callers = d.callers := by cases checkedV.segment <;> assumption
  refine ⟨inside,t,u,checkedF,checkedV,frameF,frameV,readF,readV,
    ⟨Scan.source_of_read h.source frameF readF,
      RootPhysical.alloc_live h.live frameF callersF (Hoare.AllocReadEffect.of_read readF),
      paired_after_read h.pair frameF frameV callersV readF readV,
      readF.1.2.1.trans h.snapshot,by have := h.lower; omega,by omega,
      inputs_after agreeF cursorF lengthF,inputs_after agreeV cursorV lengthV⟩⟩

theorem search (h : SearchInv a memory begin previous c d cursor)
    (old : Option (List Nat))
    (decrease : old = none ∨ ∃ rank, old = some [rank] ∧ a.n-cursor < rank) :
    ∃ t u finish, ReadPaths a
      {c with todo := .loopHead RootPhysical.physicalPrep RootPhysical.physicalCond RootPhysical.physicalAnn RootPhysical.physicalBody old :: c.todo}
      {d with todo := .loopHead physicalPrep physicalCond physicalAnn physicalBody old :: d.todo} t u ∧
      SearchInv a memory begin previous t u finish ∧ RootPhysical.physicalTest a memory finish = false ∧
      t.todo = c.todo ∧ u.todo = d.todo := by
  have cap : a.n ≤ 16777214 := h.source.1.1.1
  exact cursor_loop a _ _ _ _ _ _ _ _ a.n (by omega) (RootPhysical.physicalTest a memory)
    (SearchInv a memory begin previous) (fun _ _ _ _ _ inv => inv.todo _ _)
    (fun _ _ _ inv => ⟨frozen_checks inv.source inv.readsF inv.upper,variant_checks inv.source inv.pair inv.readsV inv.upper⟩)
    (fun _ _ _ inv => prepare inv)
    (fun _ _ _ inv => ⟨frozen_ranks inv.readsF inv.upper cap,variant_ranks inv.readsV inv.upper cap⟩)
    (fun _ _ _ inv selected => advance inv selected) c d cursor old h.upper h decrease

theorem search_checked (h : SearchInv a memory begin previous c d cursor) :
    ∃ t u finish, Checked lexerS3 a RootPhysical.physicalLoop c .normal [] t ∧
      Checked shapeProgram a physicalLoop d .normal [] u ∧
      ReadPaths a {c with todo := .stmt RootPhysical.physicalLoop :: c.todo}
        {d with todo := .stmt physicalLoop :: d.todo} t u ∧
      SearchInv a memory begin previous t u finish ∧ RootPhysical.physicalTest a memory finish = false ∧
      t.todo = c.todo ∧ u.todo = d.todo := by
  obtain ⟨t,u,finish,path,inv,stopped,tailF,tailV⟩ := search h none (Or.inl rfl)
  have checkedF := checked_while_from_path lexerS3 a c RootPhysical.physicalCond path.frozen tailF
  have checkedV : Checked shapeProgram a physicalLoop d .normal [] u := by
    rw [physical_shape]
    exact checked_while_from_path shapeProgram a d physicalCond path.variant tailV
  have startF := ReadPath.todoStep lexerS3 a RootPhysical.keep
    {c with todo := .stmt RootPhysical.physicalLoop :: c.todo}
    (step_while lexerS3 c RootPhysical.physicalPrep RootPhysical.physicalBody RootPhysical.physicalCond RootPhysical.physicalAnn)
  have startV : ReadPath shapeProgram a RootPhysical.keep {d with todo := .stmt physicalLoop :: d.todo}
      {d with todo := .loopHead physicalPrep physicalCond physicalAnn physicalBody none :: d.todo} := by
    rw [physical_shape]
    exact ReadPath.todoStep shapeProgram a RootPhysical.keep _ (step_while shapeProgram d physicalPrep physicalBody physicalCond physicalAnn)
  exact ⟨t,u,finish,checkedF,checkedV,⟨startF.trans path.frozen,startV.trans path.variant⟩,inv,stopped,tailF,tailV⟩

#print axioms search
#print axioms search_checked
end S4Shape.V2.RootJoint.Physical
