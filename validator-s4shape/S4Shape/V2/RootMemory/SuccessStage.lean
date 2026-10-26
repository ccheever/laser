import S4Shape.V2.RootMemory.SuccessSelection

-- @ref LLP 0002.003#118-s4-the-route — close successful root-line replay over literal classification, attributes, newline and base advance.
namespace S4Shape.V2.RootMemory.SuccessStage
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootSplit RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem replay (a : EntryInput) (base : Nat) :
    Stages.StageTransition a (.recovery base) Stages.HeaderOrExit
      (fun c => c.frame.read c.state "refusal@6753" = .ok (u32 0)) := by
  intro c d aligned zeroRead
  obtain ⟨⟨l,s,count,savedDepth,refusal,badCol,baseEq,scanned⟩,pair,todoV⟩ := aligned
  subst base
  have originalScanned := scanned
  obtain ⟨facts,current,nref,line,stateBase,stack,saved,savedBound,bound,badLower,badUpper,
    seen,depth,noSeen,successLedger,recoveryLedger,credit0,inputs,todoF⟩ := scanned
  obtain ⟨header,inside,basePos,posFinish,finishNext,nextBound,advanced,nonspace,noncomment,lineInputs⟩ := facts
  have refusalRead := inputs ("refusal@6753",u32 refusal) (by simp)
  have refusalZero : refusal = 0 := by
    have equal : u32 refusal = u32 0 := Except.ok.inj (refusalRead.symm.trans zeroRead)
    have bits : BitVec.ofNat 32 refusal = BitVec.ofNat 32 0 := eq_of_heq (Value.bits.inj equal).2
    have numbers := congrArg BitVec.toNat bits
    simpa only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show refusal < 2^32 by omega)] using numbers
  subst refusal
  have finishRead : Inputs c [("end@5725",u64 l.finish)] := by
    intro nv member
    rcases List.mem_singleton.mp member with rfl
    exact lineInputs _ (by simp)
  have nextRead : Inputs c [("next@5638",u64 l.next),("consumed@5293",u64 a.n)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl <;> exact lineInputs _ (by simp)
  have credit : Credit a s.ntok (if s.nref = 0 ∧ s.depth = 0 then 1 else 0) := by
    simpa using credit0
  obtain ⟨p,q,⟨selectedF⟩,⟨selectedV⟩,current1,stack1,pair1,keep1F,keep1V,pTodo,qTodo⟩ := SuccessSelection.replay a
    {c with todo := .stmt advance :: marker l.header.s.base a.n}
    {d with todo := .stmt Stages.advance :: Stages.marker l.header.s.base a.n}
    s count l.pos (current_todo current _) stack (AttributeStep.pair_todo pair _ _)
    (by intro nv member; have equal : nv = ("refusal@6753",u32 0) := by simpa [recoveryEnv] using member
        subst nv; exact zeroRead)
  have actualSelectF : FrozenEmit.SourcePrefix (rootWrites a) c p := by
    change c.todo = .stmt recovery :: .stmt advance :: marker l.header.s.base a.n at todoF
    simpa only [Split.restore_todo todoF] using selectedF
  have actualSelectV : ByteLockstep.Prefix (rootWrites a) d q := by
    change d.todo = .stmt Stages.recovery :: .stmt Stages.advance :: Stages.marker l.header.s.base a.n at todoV
    simpa only [Split.restore_todo todoV] using selectedV
  have countRead : Inputs p (setupEnv0 count) := by
    intro nv member
    have equal : nv = ("count@5214",u64 count) := by simpa [setupEnv0] using member
    subst nv
    exact current1.2.2.2.2.1 _ (by simp)
  have stateReads : Inputs p [("s@5117.first",u32 s.first),("s@5117.second",u32 s.second)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl <;> exact current1.2.2.2.2.1 _ (by simp [LexState.values])
  obtain ⟨r,v,attrsF,⟨attrsV⟩,attrsEffectF,attrsEffectV,pair2,keep2F,keep2V,vTodo⟩ := AttributeReplay.replay a
    {p with todo := .stmt newline :: .stmt advance :: marker l.header.s.base a.n}
    {q with todo := .stmt NewlineCode.newline :: .stmt Stages.advance :: Stages.marker l.header.s.base a.n}
    count s.first s.second stack1.2.1 (Split.live_todo current1.2.1 _) current1.1
    (AttributeStep.pair_todo pair1 _ _) countRead stateReads
  have current2 := current_after_attrs current1 attrsEffectF attrsF.immutable keep2F
  have stack2 := stack_after_attrs current1.1 attrsEffectF stack1
  have finish2 : Inputs r [("end@5725",u64 l.finish)] := by
    intro nv member
    rcases List.mem_singleton.mp member with rfl
    exact (keep2F "end@5725" (by simp [keep])).trans
      ((keep1F "end@5725" (by simp [keep])).trans (finishRead ("end@5725",u64 l.finish) (by simp)))
  have ordered : s.base ≤ l.finish := by omega
  have finishBound : l.finish ≤ a.n := by omega
  obtain ⟨m,n,⟨newlineF⟩,⟨newlineV⟩,current3,stack3,pair3,keep3F,keep3V,mTodo,nTodo⟩ := NewlineReplay.replay a
    {r with todo := .stmt advance :: marker l.header.s.base a.n}
    {v with todo := .stmt Stages.advance :: Stages.marker l.header.s.base a.n}
    s count l.pos l.finish (current_todo current2 _) stack2 (AttributeStep.pair_todo pair2 _ _) ordered finishBound finish2 credit
  have successF := PairedBlocks.source_seq {p with todo := .stmt advance :: marker l.header.s.base a.n}
    r m attributes newline attrsF
    ((CallLockstep.effect_bytes attrsEffectF).weaken (fun _ h => attr_writes_root current1.1 h)) newlineF
  have successV := PairedBlocks.variant_seq_prefix {q with todo := .stmt Stages.advance :: Stages.marker l.header.s.base a.n}
    v n AttributeCode.attributes NewlineCode.newline
    (⟨attrsV.count,attrsV.path,attrsV.bytes.weaken (fun _ h => attr_writes_root current1.1 h)⟩)
    vTodo newlineV
  have actualSuccessF : FrozenEmit.SourcePrefix (rootWrites a) p m := by
    change p.todo = .stmt Structural.success :: .stmt advance :: marker l.header.s.base a.n at pTodo
    simpa only [←success_shape,Split.restore_todo pTodo] using successF
  have actualSuccessV : ByteLockstep.Prefix (rootWrites a) q n := by
    have shape : AttributeCode.success = .seq AttributeCode.attributes NewlineCode.newline := rfl
    change q.todo = .stmt AttributeCode.success :: .stmt Stages.advance :: Stages.marker l.header.s.base a.n at qTodo
    simpa only [←shape,Split.restore_todo qTodo] using successV
  have next3 : Inputs m [("next@5638",u64 l.next),("consumed@5293",u64 a.n)] := by
    intro nv member
    have named : nv.1 ∈ keep ∧ nv.1 ≠ "s@5117.ntok" := by
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl <;> simp [keep]
    rw [keep3F nv.1 named.1 named.2,keep2F nv.1 named.1,keep1F nv.1 named.1]
    exact nextRead nv member
  obtain ⟨t,u,⟨advanceChunk⟩,after⟩ := SuccessAdvance.replay a c m n l s count savedDepth badCol originalScanned current3 stack3 pair3 next3 mTodo nTodo
  have beforeF := PairedBlocks.source_trans actualSelectF actualSuccessF
  have beforeV := actualSelectV.trans actualSuccessV
  have positive : 0 < beforeF.count+advanceChunk.count := by have := advanceChunk.positive; omega
  exact ⟨t,u,⟨⟨beforeF.count+advanceChunk.count,positive,beforeF.path.trans advanceChunk.frozen,
    beforeV.trans advanceChunk.variant⟩⟩,after⟩

#print axioms replay
end S4Shape.V2.RootMemory.SuccessStage
