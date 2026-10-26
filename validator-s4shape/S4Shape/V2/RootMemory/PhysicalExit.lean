import S4Shape.V2.RootMemory.ScalarLockstep
import Validator.Showcase.LexerCore.RootPhysical.Header

-- @ref LLP 0002.003#118-s4-the-route — replay the real outer-loop exit with exact literal annotation checks.
namespace S4Shape.V2.RootMemory.PhysicalExit
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
set_option maxRecDepth 32768
set_option maxHeartbeats 3000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

private def invariantClauses : List Clause :=
  [⟨.orElse (.boolNot (.binary .le .unsigned (.local "s@5117.base") (.local "n@4773"))) (.lit (.bool true)),
      ⟨"lexer.lsr",204,20,[]⟩⟩,
   ⟨.andThen (.binary .le .unsigned (.local "s@5117.base") (.local "n@4773"))
      (.binary .le .unsigned (.local "n@4773") (.lit (u64 16777214))),⟨"lexer.lsr",204,20,[]⟩⟩,
   ⟨.orElse (.boolNot (.binary .ge .unsigned (.local "count@5214") (.lit (u64 1)))) (.lit (.bool true)),
      ⟨"lexer.lsr",204,59,[]⟩⟩,
   ⟨.andThen (.binary .ge .unsigned (.local "count@5214") (.lit (u64 1)))
      (.binary .le .unsigned (.local "count@5214") (.lit (u64 5793))),⟨"lexer.lsr",204,59,[]⟩⟩]
private theorem invariants_shape : Stages.annotation.invariants = invariantClauses := rfl
private theorem prep_shape : Stages.prep = .seq .skip .skip := rfl

theorem literal_checks (a : EntryInput) (d : Config) (base count : Nat)
    (baseBound : base ≤ a.n) (inputBound : a.n ≤ 16777214) (countLower : 1 ≤ count) (countUpper : count ≤ 5793)
    (reads : Inputs d [("s@5117.base",u64 base),("n@4773",u64 a.n),("count@5214",u64 count)]) :
    checkClauses d.frame d.state Stages.annotation.invariants = .ok none := by
  have hb := reads ("s@5117.base",u64 base) (by simp)
  have hn := reads ("n@4773",u64 a.n) (by simp)
  have hc := reads ("count@5214",u64 count) (by simp)
  rw [invariants_shape]
  simp (disch := omega) [invariantClauses,checkClauses,evalBool,eval,hb,hn,hc,u64,
    unsigned_le,unsigned_ge,Value.asBool,Width.bits,Nat.mod_eq_of_lt,baseBound,inputBound,countLower,countUpper,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem literal_exit (a : EntryInput) (d : Config) (previous : Option (List Nat)) (count : Nat)
    (inputBound : a.n ≤ 16777214) (countLower : 1 ≤ count) (countUpper : count ≤ 5793)
    (reads : Inputs d [("s@5117.base",u64 a.n),("n@4773",u64 a.n),("count@5214",u64 count)])
    (todo : d.todo = Stages.headTasks previous) :
    Steps shapeProgram 5 d {d with todo := Stages.outerRest} := by
  let final := {d with todo := Stages.outerRest}
  let tested := {d with todo := .loopTest Stages.prep Stages.condition Stages.annotation Stages.body previous :: Stages.outerRest}
  let started := {d with todo := .stmt Stages.prep :: tested.todo}
  have first : step shapeProgram d = .next started := by
    have law := step_loopHead (prep := Stages.prep) (cond := Stages.condition) (body := Stages.body)
      (previous := previous) shapeProgram final
      (literal_checks a d a.n count (Nat.le_refl _) inputBound countLower countUpper reads)
    change step shapeProgram {d with todo := Stages.headTasks previous} = .next started at law
    simpa only [Split.restore_todo todo] using law
  have middle : Steps shapeProgram 3 started tested := by
    change Steps shapeProgram 3 {d with todo := .stmt Stages.prep :: tested.todo} tested
    rw [prep_shape]
    exact .cons (by rfl) (.cons (by rfl) (.single (by rfl)))
  have test : evalBool d.frame d.state Stages.condition = .ok false := by
    have hb := reads ("s@5117.base",u64 a.n) (by simp)
    have hn := reads ("n@4773",u64 a.n) (by simp)
    simp [Stages.condition_shape,evalBool,eval,hb,hn,u64,unsigned_lt,Value.asBool,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
  have last : step shapeProgram tested = .next final := step_loopTest_false shapeProgram final test
  exact (Steps.single first).trans (middle.trans (.single last))

private theorem keep_core : ∀ name ∈ Stages.coreNames, name ∈ RootPhysical.keep := by
  intro name member
  simp only [Stages.coreNames,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
    simp [RootPhysical.keep,LexState.names]

/-- The nonempty physical-line branch remains separate. This theorem closes
all header exits, including empty input and the header following the last line. -/
theorem replay (a : EntryInput) (previous : Option (List Nat)) :
    Stages.StageTransition a (.header previous) Stages.PhysicalExit
      (fun c => c.frame.read c.state "s@5117.base" = c.frame.read c.state "n@4773") := by
  intro c d aligned finishedRead
  obtain ⟨⟨h,hc,hprevious,inv⟩,pair,todoV⟩ := aligned
  subst c
  have baseRead := inv.1.2.2.2.2.2.2.1 ("s@5117.base",u64 h.s.base) (by simp [LexState.values])
  have nRead := inv.2.2.2.2.1 ("n@4773",u64 a.n) (by simp)
  have inputBound : a.n ≤ 16777214 := inv.1.1.1.1.1
  have baseBound : h.s.base ≤ a.n := inv.1.2.1.2.2.2.2.1
  have finished : h.s.base = a.n := by
    rw [baseRead,nRead] at finishedRead
    have bits : BitVec.ofNat 64 h.s.base = BitVec.ofNat 64 a.n := by
      have values := Except.ok.inj finishedRead
      exact eq_of_heq (Value.bits.inj values).2
    have nums := congrArg BitVec.toNat bits
    simpa only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show h.s.base < 2^64 by omega),
      Nat.mod_eq_of_lt (show a.n < 2^64 by omega)] using nums
  obtain ⟨t,path,root,constants,todoF⟩ := RootPhysical.header_admission a h inv
  obtain ⟨nf,stepsF,safeF,immutableF,frameF,callersF,effectF⟩ := path
  have finite : RootSplit.Path a h.c t := RootPhysical.path_of_read inv.2.2.1
    ⟨nf,stepsF,safeF,immutableF,frameF,callersF,effectF⟩
  have cur : RootSplit.Current a t h.s h.count := by
    rcases root with ⟨buf,bounded,nref,line,depth,refs,reads,tokens,refusals,stack,budget⟩
    refine ⟨buf,Split.live_after inv.2.2.1 finite.effect,finite.effect.2.1.trans inv.2.2.2.1,bounded,?_,tokens,refusals⟩
    intro nv member
    simp only [List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with state | rfl | rfl | rfl
    · exact reads nv (List.mem_append_left _ state)
    · exact reads _ (by simp)
    · exact constants _ (by simp)
    · exact constants _ (by simp)
  have exited : RootSplit.Exited a t := by
    refine ⟨h.s,h.count,a.n,cur,?_,by omega,by omega,?_,?_,?_,?_,?_⟩
    · have := root.2.2.2.1; omega
    · intro _; exact ⟨finished,rfl⟩
    · simpa only [←finished] using root.2.2.2.2.2.2.2.2.2.1
    · simpa only [RootBudget,pendingNewline,finished] using root.2.2.2.2.2.2.2.2.2.2
    · intro nv member
      rcases List.mem_singleton.mp member with rfl
      exact constants _ (by simp)
    · simpa only [finished,Nat.lt_irrefl,↓reduceIte] using todoF
  have stack : IndentStack a h.c a.scratch h.count h.s.base := inv.1.2.2.2.2.2.2.2.2.2.1
  have readsV : Inputs d [("s@5117.base",u64 a.n),("n@4773",u64 a.n),("count@5214",u64 h.count)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl
    · rw [← pair.reads "s@5117.base" (by simp [Stages.readNames,Stages.coreNames]),baseRead,finished]
    · rw [← pair.reads "n@4773" (by simp [Stages.readNames,Stages.coreNames]),nRead]
    · rw [← pair.reads "count@5214" (by simp [Stages.readNames,Stages.coreNames])]
      exact inv.1.2.2.2.2.2.2.1 ("count@5214",u64 h.count) (by simp)
  let u := {d with todo := Stages.outerRest}
  have stepsV := literal_exit a d previous h.count inputBound stack.1 stack.2.1 readsV todoV
  have positive : 0 < nf := by
    cases nf with
    | zero =>
      cases stepsF
      have same := inv.2.2.2.2.2.1.symm.trans (by simpa [finished] using todoF)
      have lengths := congrArg List.length same
      change 3 = 2 at lengths
      omega
    | succ n => omega
  refine ⟨t,u,⟨⟨_,positive,stepsF,⟨5,stepsV,.refl _ _⟩⟩⟩,.eof,trivial,exited,?_,rfl⟩
  refine ⟨?_,?_,Split.live_todo pair.live _,pair.callers,?_,pair.bufferDistinct⟩
  · intro addr member
    obtain ⟨bytes,initialized⟩ := pair.memory addr member
    exact ⟨(congrFun effectF.1.2.1 addr).trans bytes,(congrFun effectF.1.2.2.1 addr).trans initialized⟩
  · intro name member
    rw [frameF]
    exact pair.buffers name member
  · intro name member
    rw [frameF]
    have kept := effectF.1.2.2.2.2.2 name (keep_core name member)
    exact kept.trans (pair.reads name member)

#print axioms literal_checks
#print axioms literal_exit
#print axioms replay
end S4Shape.V2.RootMemory.PhysicalExit
