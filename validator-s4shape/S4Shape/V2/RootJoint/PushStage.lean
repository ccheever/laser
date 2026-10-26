import S4Shape.V2.RootJoint.CleanFinishPair

-- @ref LLP 0002.003.001#3-how-v2s-semantic-rows-are-proved-decision-10-and-the-method-panel — close the entire charged push route once for both root fields.
namespace S4Shape.V2.RootJoint.Indentation
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootMemory RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem push_replay (emits : PushEmit.Calls) (calls : Scan.Calls) (emit : EmitRefines) (scan : ScanRefines)
    (a : EntryInput) (c d : Config) (l : Line) (s : LexState) (depth : Nat)
    (ready : SnapshotReady a c l s depth) (pair : Stages.StatePair a (.afterSnapshot l.header.s.base) c d)
    (zeroV : d.frame.read d.state "refusal@6753" = .ok (u32 0))
    (todoV : d.todo = .stmt Stages.afterSnapshot :: Stages.marker l.header.s.base a.n)
    (flat : s.depth=0) (tab : l.tab=false)
    (larger : levelIndent c a.scratch (l.header.count-1) < l.pos-s.base) :
    ∃ t u, Nonempty (ByteLockstep.Chunk (rootWrites a) c d t u) ∧
      JointStages.Aligned a (.recovery l.header.s.base) t u := by
  obtain ⟨p,q,admittedF,admittedV,pair1,ctx1,stack1,agreeF,agreeV,tailF1,tailV1,memory⟩ :=
    changed_admission_pair true a c d l s depth ready pair zeroV todoV flat tab larger
  have largerP : levelIndent p a.scratch (l.header.count-1) < l.pos-s.base := by
    simpa only [levelIndent,memory] using larger
  obtain ⟨r,v,storedF,storedV,pair2,ctx2,stack2,arguments,codesF,codesV,tailF2,tailV2⟩ :=
    push_stores_pair a p q l s l.header.count depth (levelIndent c a.scratch (l.header.count-1))
      ctx1 stack1 pair1 agreeF agreeV tailF1 tailV1 largerP
  have ledger := ready.2.2.2.2.2.2.2.2.1
  have originalStack := ready.2.2.2.2.2.2.2.1
  have credit : Credit a s.ntok 1 := by
    have paid := ledger.1.2.1
    have baseBound := ctx1.current.2.2.2.1.2.2.2.2.1
    exact ⟨by omega,ledger.1.2.2.2.2⟩
  obtain ⟨m,n,emittedF,emittedV,pair3,ctx3,stack3,codes3F,codes3V,tailF3,tailV3⟩ :=
    PushEmit.replay emits a r v l s (l.header.count+1) depth ctx2 stack2 credit pair2 arguments codesF codesV tailF2 tailV2
  have balance : Balances (PushEmit.emitted s) l.header.count (l.header.count+1) l.pos :=
    balances_push a s l.header.count l.pos ledger originalStack.1 (push_leading originalStack larger) flat
  obtain ⟨t,u,⟨last⟩,after⟩ := clean_finish_pair calls scan a m n l (PushEmit.emitted s) depth (l.header.count+1)
    ctx3 stack3 balance pair3 codes3F codes3V tailF3 tailV3
  have prefixF := admittedF.trans (storedF.trans emittedF)
  have prefixV := admittedV.trans (storedV.trans emittedV)
  exact ⟨t,u,⟨⟨prefixF.count+last.count,by have := last.positive; omega,prefixF.steps.trans last.frozen,
    (⟨prefixV.count,prefixV.steps,CallLockstep.effect_bytes prefixV.effect⟩ : ByteLockstep.Prefix (rootWrites a) d n).trans last.variant⟩⟩,after⟩

#print axioms push_replay
end S4Shape.V2.RootJoint.Indentation
