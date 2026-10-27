import SInline.RootInitialization
import S4Shape.V2.RootMemory.PhysicalExit

-- @ref LLP 0002.003#118-s4-the-route — reuse the frozen header admission and literal checks for the actual inlined outer-loop exit.
namespace SInline.RootPhysicalExit
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules
open S4Shape.V2.RootMemory
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
private theorem prep_shape : RootCode.prep = .seq .skip .skip := rfl

theorem literal_exit (a : EntryInput) (d : Config) (previous : Option (List Nat)) (count : Nat)
    (inputBound : a.n ≤ 16777214) (countLower : 1 ≤ count) (countUpper : count ≤ 5793)
    (reads : Inputs d [("s@5117.base",u64 a.n),("n@4773",u64 a.n),("count@5214",u64 count)])
    (todo : d.todo = RootCode.headTasks previous) :
    Steps inlineProgram 5 d {d with todo := RootCode.outerRest} := by
  let final := {d with todo := RootCode.outerRest}
  let tested := {d with todo := .loopTest RootCode.prep Stages.condition Stages.annotation RootCode.body previous :: RootCode.outerRest}
  let started := {d with todo := .stmt RootCode.prep :: tested.todo}
  have first : step inlineProgram d = .next started := by
    have law := Hoare.CoreRules.step_loopHead (prep := RootCode.prep) (cond := Stages.condition) (body := RootCode.body)
      (previous := previous) inlineProgram final
      (S4Shape.V2.RootMemory.PhysicalExit.literal_checks a d a.n count (Nat.le_refl _) inputBound countLower countUpper reads)
    change step inlineProgram {d with todo := RootCode.headTasks previous} = .next started at law
    simpa only [Split.restore_todo todo] using law
  have middle : Steps inlineProgram 3 started tested := by
    change Steps inlineProgram 3 {d with todo := .stmt RootCode.prep :: tested.todo} tested
    rw [prep_shape]
    exact .cons (by rfl) (.cons (by rfl) (.single (by rfl)))
  have test : evalBool d.frame d.state Stages.condition = .ok false := by
    have hb := reads ("s@5117.base",u64 a.n) (by simp)
    have hn := reads ("n@4773",u64 a.n) (by simp)
    simp [Stages.condition_shape,evalBool,eval,hb,hn,u64,Hoare.CoreRules.unsigned_lt,Value.asBool,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
  have last : step inlineProgram tested = .next final := Hoare.CoreRules.step_loopTest_false inlineProgram final test
  exact (Steps.single first).trans (middle.trans (.single last))

private theorem keep_core : ∀ name ∈ Stages.coreNames, name ∈ RootPhysical.keep := by
  intro name member
  simp only [Stages.coreNames,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
    simp [RootPhysical.keep,LexState.names]


theorem replay (o : S4Shape.V2.RootJoint.Origin) (previous : Option (List Nat)) :
    ∀ c d, RootRelation.State o (.header previous) c d →
      c.frame.read c.state "s@5117.base" = c.frame.read c.state "n@4773" →
      ∃ t u, Nonempty (RootRelation.PairedPrefix o c d t u) ∧ RootRelation.State o .eof t u := by
  intro c d paired finishedRead
  let a := o.af
  obtain ⟨⟨h,hc,hprevious,inv⟩,pair,todoV⟩ := paired.joint.aligned
  subst c
  have baseRead := inv.1.2.2.2.2.2.2.1 ("s@5117.base",u64 h.s.base) (by simp [LexState.values])
  have nRead := inv.2.2.2.2.1 ("n@4773",u64 a.n) (by simp [a])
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
    · rw [← RootRelation.named_reads paired "s@5117.base" (by simp [Stages.readNames,Stages.coreNames]),baseRead,finished]
    · rw [← RootRelation.named_reads paired "n@4773" (by simp [Stages.readNames,Stages.coreNames]),nRead]
    · rw [← RootRelation.named_reads paired "count@5214" (by simp [Stages.readNames,Stages.coreNames])]
      exact inv.1.2.2.2.2.2.2.1 ("count@5214",u64 h.count) (by simp)
  let u := {d with todo := RootCode.outerRest}
  have stepsV := literal_exit a d previous h.count inputBound stack.1 stack.2.1 readsV (by exact paired.actualTodo)

  obtain ⟨targetPath,targetAuthority⟩ := RootRelation.protect o
    (RootPath.Prefix.mk 5 stepsV (ByteEffect.refl _ _)) paired.authority
  obtain ⟨targetPath⟩ := targetPath
  have targetLive : LiveFrame inlineRoot u := Split.live_todo paired.live _
  have afterPair : Stages.StatePair a .eof t (Projection.config S4Shape.V2.shapeRoot.locals.length u) := by
    refine ⟨?_,?_,Projection.root_live u targetLive,pair.callers,?_,pair.bufferDistinct⟩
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
  have sourcePath : S4Shape.Callee.Prefix lexerS3 a h.c t :=
    ⟨finite.count,finite.steps,finite.safe,finite.immutable⟩
  exact ⟨t,u,⟨⟨sourcePath,targetPath,ByteEffect.refl _ _⟩⟩,
    RootRelation.state o .eof t u exited afterPair targetLive rfl targetAuthority trivial⟩

#print axioms replay
end SInline.RootPhysicalExit
