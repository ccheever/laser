import SInline.RootRead
import SInline.CursorLoop
import S4Shape.V2.RootJoint.PhysicalSearch

-- @ref LLP 0002.003#118-s4-the-route — execute every actual newline-search iteration while reusing V2's original physical-search joint invariant.
namespace SInline.RootSearch
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2.RootMemory S4Shape.V2.RootJoint
open S4Shape.V2.RootJoint.Physical
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 structure Inv (a : EntryInput) (memory : Mem) (begin : Nat) (previous : Option (List Nat))
    (c d : Config) (i : Nat) : Prop where
   logical : S4Shape.V2.RootJoint.Physical.SearchInv a memory begin previous c
     (Projection.config S4Shape.V2.shapeRoot.locals.length d) i
   live : LiveFrame inlineRoot d

 theorem Inv.todo (h : Inv a memory begin previous c d i) (tasksF tasksV : List Task) :
    Inv a memory begin previous {c with todo := tasksF} {d with todo := tasksV} i :=
   ⟨h.logical.todo tasksF tasksV,Split.live_todo h.live _⟩

 theorem cursor_projected (live : LiveFrame inlineRoot d) (inputs : Inputs d (cursorEnv a i)) :
    Inputs (Projection.config S4Shape.V2.shapeRoot.locals.length d) (cursorEnv a i) := by
   intro nv member
   simp only [cursorEnv,List.mem_cons,List.not_mem_nil,or_false] at member
   rcases member with rfl | rfl
   all_goals apply Eq.trans (Projection.named_read S4Shape.V2.shapeRoot inlineRoot d root_original_locals live.shape _ (by dsimp only; decide +kernel))
   all_goals exact inputs _ (by simp [cursorEnv])

 private theorem inputs_after (agree : Symbolic.Agrees c.frame c.state env)
    (cursor : Symbolic.read env "physical_end@5453" = .ok (u64 i))
    (length : Symbolic.read env "n@4773" = .ok (u64 a.n)) : Inputs c (cursorEnv a i) := by
   intro nv member
   simp only [cursorEnv,List.mem_cons,List.not_mem_nil,or_false] at member
   rcases member with rfl | rfl
   · exact agree _ _ cursor
   · exact agree _ _ length

 theorem checks (h : Inv a memory begin previous c d i) :
    checkClauses d.frame d.state physicalAnn.invariants = .ok none :=
   CodeContext.clauses_same (ProjectionObservations.plain_reads _ _ _) (fun _ => .refl _) _ _
     (variant_checks h.logical.source h.logical.pair h.logical.readsV h.logical.upper)

 theorem prepare (h : Inv a memory begin previous c d i) : ∃ t u,
    Checked lexerS3 a RootPhysical.physicalPrep c .normal [] t ∧ Checked inlineProgram a physicalPrep d .normal [] u ∧
    t.frame = c.frame ∧ u.frame = d.frame ∧
    ReadEffect RootPhysical.keep c.frame c.state t.state ∧ ReadEffect RootPhysical.keep d.frame d.state u.state ∧
    Inv a memory begin previous t u i ∧
    evalBool t.frame t.state RootPhysical.physicalCond = .ok (RootPhysical.physicalTest a memory i) ∧
    evalBool u.frame u.state physicalCond = .ok (RootPhysical.physicalTest a memory i) := by
  have cap : a.n ≤ 16777214 := h.logical.source.1.1.1
  obtain ⟨envF,execF,cursorF,lengthF,testF⟩ := Frozen.prepare_exec a c.state.mem i (cursorEnv a i) cap h.logical.upper rfl rfl
  obtain ⟨envV,execV,cursorV,lengthV,testV⟩ := physical_prepare_exec a c.state.mem i (cursorEnv a i) cap h.logical.upper rfl rfl
  obtain ⟨t,checkedF,frameF,readF,agreeF,_⟩ := Symbolic.execControlRead_sound lexerS3 a RootPhysical.physicalPrep c
    h.logical.live.shape h.logical.live.distinct (agrees_of_inputs h.logical.readsF)
    (Scan.source_lengths h.logical.source) (Scan.source_fetch h.logical.source) execF
  obtain ⟨u,checkedV,frameV,readV,agreeV⟩ := RootRead.execute a c d physicalPrep _ _ h.logical.source h.logical.pair
    h.live (RootRead.inputs h.logical.readsV) execV
  have source := Scan.source_of_read h.logical.source frameF readF
  have callersF : t.callers = c.callers := by cases checkedF.segment <;> assumption
  have callersV : u.callers = d.callers := by cases checkedV.segment <;> assumption
  have pair := RootRead.paired_after_read h.logical.pair h.live frameF frameV callersV readF readV
  have liveV := RootPhysical.alloc_live h.live frameV callersV (Hoare.AllocReadEffect.of_read readV)
  refine ⟨t,u,checkedF,checkedV,frameF,frameV,readF,readV,
    ⟨⟨source,RootPhysical.alloc_live h.logical.live frameF callersF (Hoare.AllocReadEffect.of_read readF),pair,
      readF.1.2.1.trans h.logical.snapshot,h.logical.lower,h.logical.upper,inputs_after agreeF cursorF lengthF,
      cursor_projected liveV (inputs_after agreeV cursorV lengthV)⟩,liveV⟩,?_,?_⟩
  · unfold evalBool
    rw [Symbolic.eval_sound agreeF (Scan.source_lengths source) _ _ testF,h.logical.snapshot]
    rfl
  · unfold evalBool
    rw [Symbolic.eval_sound agreeV (RootRead.source_lengths source pair) _ _ testV,h.logical.snapshot]
    rfl

 theorem advance (h : Inv a memory begin previous c d i)
    (test : RootPhysical.physicalTest a memory i = true) : i < a.n ∧ ∃ t u,
    Checked lexerS3 a RootPhysical.physicalBody c .normal [] t ∧ Checked inlineProgram a physicalBody d .normal [] u ∧
    t.frame = c.frame ∧ u.frame = d.frame ∧
    ReadEffect RootPhysical.keep c.frame c.state t.state ∧ ReadEffect RootPhysical.keep d.frame d.state u.state ∧
    Inv a memory begin previous t u (i+1) := by
  have inside : i < a.n := by
    simp only [RootPhysical.physicalTest,Bool.and_eq_true,decide_eq_true_eq] at test
    exact test.1
  have cap : a.n ≤ 16777214 := h.logical.source.1.1.1
  obtain ⟨envF,execF,cursorF,lengthF⟩ := Frozen.advance_exec a c.state.mem i (cursorEnv a i) cap inside rfl rfl
  obtain ⟨envV,execV,cursorV,lengthV⟩ := physical_advance_exec a c.state.mem i (cursorEnv a i) cap inside rfl rfl
  obtain ⟨t,checkedF,frameF,readF,agreeF,_⟩ := Symbolic.execControlRead_sound lexerS3 a RootPhysical.physicalBody c
    h.logical.live.shape h.logical.live.distinct (agrees_of_inputs h.logical.readsF)
    (Scan.source_lengths h.logical.source) (Scan.source_fetch h.logical.source) execF
  obtain ⟨u,checkedV,frameV,readV,agreeV⟩ := RootRead.execute a c d physicalBody _ _ h.logical.source h.logical.pair
    h.live (RootRead.inputs h.logical.readsV) execV
  have callersF : t.callers = c.callers := by cases checkedF.segment <;> assumption
  have callersV : u.callers = d.callers := by cases checkedV.segment <;> assumption
  have liveV := RootPhysical.alloc_live h.live frameV callersV (Hoare.AllocReadEffect.of_read readV)
  refine ⟨inside,t,u,checkedF,checkedV,frameF,frameV,readF,readV,
    ⟨⟨Scan.source_of_read h.logical.source frameF readF,
      RootPhysical.alloc_live h.logical.live frameF callersF (Hoare.AllocReadEffect.of_read readF),
      RootRead.paired_after_read h.logical.pair h.live frameF frameV callersV readF readV,
      readF.1.2.1.trans h.logical.snapshot,by have := h.logical.lower; omega,by omega,
      inputs_after agreeF cursorF lengthF,cursor_projected liveV (inputs_after agreeV cursorV lengthV)⟩,liveV⟩⟩

 theorem search (h : Inv a memory begin previous c d cursor) (old : Option (List Nat))
    (decrease : old = none ∨ ∃ rank, old = some [rank] ∧ a.n-cursor < rank) :
    ∃ t u finish, CursorLoop.ReadPaths inlineProgram a
      {c with todo := .loopHead RootPhysical.physicalPrep RootPhysical.physicalCond RootPhysical.physicalAnn RootPhysical.physicalBody old::c.todo}
      {d with todo := .loopHead physicalPrep physicalCond physicalAnn physicalBody old::d.todo} t u ∧
      Inv a memory begin previous t u finish ∧ RootPhysical.physicalTest a memory finish = false ∧
      t.todo = c.todo ∧ u.todo = d.todo := by
  have cap : a.n ≤ 16777214 := h.logical.source.1.1.1
  exact CursorLoop.cursor_loop inlineProgram a _ _ _ _ _ _ _ _ a.n (by omega) (RootPhysical.physicalTest a memory)
    (Inv a memory begin previous) (fun _ _ _ _ _ inv => inv.todo _ _)
    (fun _ _ _ inv => ⟨frozen_checks inv.logical.source inv.logical.readsF inv.logical.upper,checks inv⟩)
    (fun _ _ _ inv => prepare inv)
    (fun _ _ _ inv => ⟨frozen_ranks inv.logical.readsF inv.logical.upper cap,
      variant_ranks (RootRead.inputs inv.logical.readsV) inv.logical.upper cap⟩)
    (fun _ _ _ inv selected => advance inv selected) c d cursor old h.logical.upper h decrease

 theorem search_checked (h : Inv a memory begin previous c d cursor) :
    ∃ t u finish, Checked lexerS3 a RootPhysical.physicalLoop c .normal [] t ∧
      Checked inlineProgram a physicalLoop d .normal [] u ∧
      CursorLoop.ReadPaths inlineProgram a {c with todo := .stmt RootPhysical.physicalLoop::c.todo}
        {d with todo := .stmt physicalLoop::d.todo} t u ∧
      Inv a memory begin previous t u finish ∧ RootPhysical.physicalTest a memory finish = false ∧
      t.todo = c.todo ∧ u.todo = d.todo := by
  obtain ⟨t,u,finish,path,inv,stopped,tailF,tailV⟩ := search h none (Or.inl rfl)
  have checkedF := checked_while_from_path lexerS3 a c RootPhysical.physicalCond path.frozen tailF
  have checkedV : Checked inlineProgram a physicalLoop d .normal [] u := by
    rw [physical_shape]
    exact checked_while_from_path inlineProgram a d physicalCond path.variant tailV
  have startF := ReadPath.todoStep lexerS3 a RootPhysical.keep
    {c with todo := .stmt RootPhysical.physicalLoop::c.todo}
    (step_while lexerS3 c RootPhysical.physicalPrep RootPhysical.physicalBody RootPhysical.physicalCond RootPhysical.physicalAnn)
  have startV : ReadPath inlineProgram a RootPhysical.keep {d with todo := .stmt physicalLoop::d.todo}
      {d with todo := .loopHead physicalPrep physicalCond physicalAnn physicalBody none::d.todo} := by
    rw [physical_shape]
    exact ReadPath.todoStep inlineProgram a RootPhysical.keep _ (step_while inlineProgram d physicalPrep physicalBody physicalCond physicalAnn)
  exact ⟨t,u,finish,checkedF,checkedV,⟨startF.trans path.frozen,startV.trans path.variant⟩,inv,stopped,tailF,tailV⟩

#print axioms search
#print axioms search_checked
end SInline.RootSearch
