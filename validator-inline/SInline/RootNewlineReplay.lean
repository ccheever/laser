import SInline.RootNewlineYes

-- @ref LLP 0002.003#118-s4-the-route — close both actual structural-newline branches, including emit suppression after refusals.
namespace SInline.RootNewlineReplay
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape S4Shape.V2.RootMemory RootSplit RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem literal_test (depth : Nat) (bound : depth < 2^64) :
    Symbolic.eval [("s@5117.depth",u64 depth)] Symbolic.noLengths RootNewlineCode.test =
      .ok (.bool (decide (depth = 0))) := by
  simp [RootNewlineCode.test_shape,Symbolic.eval,Symbolic.read,u64,unsigned_eq,bits_beq,
    Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem replay (a : EntryInput) (c d : Config) (s : LexState) (count paid finish : Nat)
    (current : Current a c s count) (stack : IndentStack a c a.scratch count paid)
    (liveV : LiveFrame inlineRoot d)
    (pair : Stages.StatePair a (.recovery base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (ordered : s.base ≤ finish) (finishBound : finish ≤ a.n)
    (finishRead : Inputs c [("end@5725",u64 finish)])
    (credit : Credit a s.ntok (if s.nref = 0 ∧ s.depth = 0 then 1 else 0)) :
    ∃ t u, Nonempty (FrozenEmit.SourcePrefix (rootWrites a) {c with todo := .stmt newline :: c.todo} t) ∧
      Nonempty (RootPath.Prefix (rootWrites a) {d with todo := .stmt RootNewlineCode.newline :: d.todo} u) ∧
      Current a t (newlined s) count ∧ IndentStack a t a.scratch count paid ∧
      Stages.StatePair a (.recovery base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ KeepRest c t ∧ KeepRest d u ∧ t.todo = c.todo ∧ u.todo = d.todo ∧ LiveFrame inlineRoot u := by
  have depthBound : s.depth < 2^64 := by
    have := current.2.2.2.1.2.2.1
    have : a.n ≤ 16777214 := current.1.1.1.1
    omega
  have inputsF : Inputs c [("s@5117.depth",u64 s.depth)] := by
    intro nv member
    rcases List.mem_singleton.mp member with rfl
    exact current.2.2.2.2.1 _ (by simp [LexState.values])
  have inputsV : Inputs d [("s@5117.depth",u64 s.depth)] := by
    intro nv member
    rcases List.mem_singleton.mp member with rfl
    exact ProjectionObservations.plain_reads _ _ _ "s@5117.depth" _
      ((pair.reads "s@5117.depth" (by simp [Stages.readNames,Stages.coreNames])).symm.trans
        (inputsF ("s@5117.depth",u64 s.depth) (by simp)))
  obtain ⟨p,q,preparedF,preparedV,effectF,effectV,paired,keepF,keepV,agreeF,agreeV⟩ := RootAttributeStep.pure a
    {c with todo := .branch newlineCond newlineYes .skip :: c.todo}
    {d with todo := .branch RootNewlineCode.test RootNewlineCode.yes .skip :: d.todo}
    newlinePrep RootNewlineCode.prep _ _ _ _ (Split.live_todo current.2.1 _) (AttributeStep.pair_todo pair _ _) (Split.live_todo liveV _)
    inputsF inputsV (nl_prep_exec s.depth) (RootNewlineCode.prep_exec s.depth)
  have testedF : evalBool p.frame p.state newlineCond = .ok (decide (s.depth = 0)) := by
    unfold evalBool
    rw [Symbolic.eval_sound agreeF (Symbolic.noLengths_sound _ _) newlineCond (.bool (decide (s.depth = 0))) (nl_prep_test s.depth depthBound)]
    rfl
  have testedV : evalBool q.frame q.state RootNewlineCode.test = .ok (decide (s.depth = 0)) := by
    unfold evalBool
    rw [Symbolic.eval_sound agreeV (Symbolic.noLengths_sound _ _) _ _ (literal_test s.depth depthBound)]
    rfl
  have targetP := Split.live_after (Split.live_todo liveV _) effectV
  have currentP := current_after_attrs current (effectF.weaken (fun _ h => h.elim)) preparedF.immutable keepF
  have stackP := stack_after_attrs current.1 (effectF.weaken (fun _ h => h.elim)) stack
  have finishP : Inputs p [("end@5725",u64 finish)] := by
    intro nv member
    rcases List.mem_singleton.mp member with rfl
    exact (keepF "end@5725" (by simp [keep])).trans (finishRead ("end@5725",u64 finish) (by simp))
  have branch : ∃ t u,
      Nonempty (FrozenEmit.SourcePrefix (rootWrites a)
        {p with todo := .stmt (if decide (s.depth = 0) then newlineYes else .skip) :: c.todo} t) ∧
      Nonempty (RootPath.Prefix (rootWrites a)
        {q with todo := .stmt (if decide (s.depth = 0) then RootNewlineCode.yes else .skip) :: d.todo} u) ∧
      Current a t (newlined s) count ∧ IndentStack a t a.scratch count paid ∧
      Stages.StatePair a (.recovery base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧ KeepRest p t ∧ KeepRest q u ∧ t.todo = c.todo ∧ u.todo = d.todo ∧ LiveFrame inlineRoot u := by
    by_cases depth : s.depth = 0
    · obtain ⟨t,u,pathF,pathV,after,stackAfter,pairAfter,keepsF,keepsV,tailF,tailV,targetU⟩ := RootNewlineYes.replay a
        {p with todo := c.todo} {q with todo := d.todo} s count paid finish (current_todo currentP _)
        stackP (Split.live_todo targetP _) (AttributeStep.pair_todo paired _ _) ordered finishBound finishP (by simpa only [depth,and_true] using credit)
      exact ⟨t,u,by simpa only [depth,decide_true,ite_true] using pathF,
        by simpa only [depth,decide_true,ite_true] using pathV,
        by simpa only [newlined,emitted,depth,and_true] using after,stackAfter,pairAfter,keepsF,keepsV,tailF,tailV,targetU⟩
    · refine ⟨{p with todo := c.todo},{q with todo := d.todo},?_,?_,?_,stackP,
        AttributeStep.pair_todo paired _ _,(Keeps.refl keep p).rest,(Keeps.refl keep q).rest,rfl,rfl,Split.live_todo targetP _⟩
      · exact ⟨⟨1,by simp only [depth,decide_false,ite_false]; exact .single rfl,.refl _ _⟩⟩
      · exact ⟨⟨1,by simp only [depth,decide_false,ite_false]; exact .single rfl,.refl _ _⟩⟩
      · simpa only [newlined,depth,and_false,ite_false,Nat.add_zero] using current_todo currentP c.todo
  obtain ⟨t,u,⟨branchF⟩,⟨branchV⟩,after,stackAfter,pairAfter,branchKeepF,branchKeepV,tailF,tailV,targetU⟩ := branch
  have pTodo : p.todo = .branch newlineCond newlineYes .skip :: c.todo := normal_todo preparedF
  have qTodo : q.todo = .branch RootNewlineCode.test RootNewlineCode.yes .skip :: d.todo := normal_todo preparedV
  have selectedF : step lexerS3 p = .next
      {p with todo := .stmt (if decide (s.depth = 0) then newlineYes else .skip) :: c.todo} := by
    simp only [step,perform,pTodo,testedF]; rfl
  have selectedV : step inlineProgram q = .next
      {q with todo := .stmt (if decide (s.depth = 0) then RootNewlineCode.yes else .skip) :: d.todo} := by
    simp only [step,perform,qTodo,testedV]; rfl
  have beforeF : FrozenEmit.SourcePrefix (rootWrites a) {c with todo := .stmt newline :: c.todo}
      {p with todo := .stmt (if decide (s.depth = 0) then newlineYes else .skip) :: c.todo} := by
    refine ⟨preparedF.count+2,?_,CallLockstep.effect_bytes (effectF.weaken (fun _ h => h.elim))⟩
    rw [newline_shape]
    exact (Steps.cons rfl preparedF.segment.path).trans (.single selectedF)
  have beforeV : RootPath.Prefix (rootWrites a) {d with todo := .stmt RootNewlineCode.newline :: d.todo}
      {q with todo := .stmt (if decide (s.depth = 0) then RootNewlineCode.yes else .skip) :: d.todo} := by
    refine ⟨preparedV.count+2,?_,CallLockstep.effect_bytes (effectV.weaken (fun _ h => h.elim))⟩
    rw [RootNewlineCode.newline_shape]
    exact (Steps.cons rfl preparedV.segment.path).trans (.single selectedV)
  exact ⟨t,u,⟨PairedBlocks.source_trans beforeF branchF⟩,⟨beforeV.trans branchV⟩,
    after,stackAfter,pairAfter,keepF.rest.trans branchKeepF,keepV.rest.trans branchKeepV,tailF,tailV,targetU⟩

#print axioms replay
end SInline.RootNewlineReplay
