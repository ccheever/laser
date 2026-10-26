import S4Shape.V2.ScanJoint.SitesEmitFrozen
import S4Shape.V2.ScanJoint.SitesEmitState

-- @ref LLP 0002.003#118-s4-the-route — close the real scan emit join by the frozen summary and the literal target body, matching their actual ordered token stores and resumed caller invariant.
namespace S4Shape.V2.ScanJoint.Sites.Emit
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules
open Simple S4Shape.EmitProof S4Shape.Callee
set_option maxRecDepth 32768
set_option maxHeartbeats 800000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem execution : EmitExecution := by
  intro o b r c f v actual liveF liveV inputF inputV todoF todoV
  have res := resources o b r c actual todoF todoV
  obtain ⟨fullInv,scanFlags,initialBounds,liveC,srcC,tokC,poolC,prefixC,advance,nextBound,kindLimit,depthBound,inputsC⟩ := c.candidate
  have invariantBefore := fullInv
  obtain ⟨oldSrc,oldTokens,oldPool,boundedBefore,startBound,cursorBefore,finishLimit,nref,line,base,
    seen,depthCharge,count,oldInputs,oldBad,oldPrefix,creditBefore,room,tail⟩ := invariantBefore
  let s := ScanSplit.Commit.preEmit b.current c.kind c.depth
  let remaining := o.available-(b.current.ntok-o.initial.ntok)
  obtain ⟨hn,hcap,bounded,credit,kindBound,ordered,finishBound,colLower,colUpper,space⟩ := res.bounds
  obtain ⟨t,pathF,liveT,effectF,stateF,prefixT,readsF,todoT,traceF⟩ := Frozen.call o.af f s
    c.kind b.cursor c.next (b.cursor-b.current.base+1) remaining liveF inputF.append.1.append.1
    inputF.append.2 res.tokens bounded res.prefix_ credit kindBound ordered finishBound colLower colUpper space todoF
  have kindV := inputV ("kind@1773",u32 c.kind) (by simp [ScanSplit.Commit.extras])
  have beginV := inputV ("begin@1610",u64 b.cursor) (by simp [ScanSplit.Commit.extras])
  have nextV := inputV ("i@1393",u64 c.next) (by simp [ScanSplit.Commit.extras])
  have baseV := inputV ("s@1319.base",u64 b.current.base)
    (by simp [ScanSplit.Commit.preEmit,ScanSplit.Commit.classified,LexState.values])
  have maxInput : o.af.n ≤ 16777214 := res.source.1.1.1
  have baseBound : b.current.base ≤ b.cursor := by have := initialBounds.2; omega
  have cursorBound : b.cursor ≤ 16777214 := by omega
  have colV : eval v.frame v.state ScanValues.Column.value = .ok (u64 (b.cursor-b.current.base+1)) := by
    simp [ScanValues.Column.value,ScanValues.Column.difference,eval,beginV,baseV,u64,Hoare.CoreRules.unsigned_sub,Hoare.CoreRules.unsigned_add,Width.bits,
      Hoare.CoreRules.ofNat64_sub b.cursor b.current.base (by omega) baseBound,←BitVec.ofNat_add,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
  obtain ⟨bk,bindK⟩ := Callee.read_binding kindV
  obtain ⟨bb,bindB⟩ := Callee.read_binding beginV
  obtain ⟨bn,bindN⟩ := Callee.read_binding nextV
  obtain ⟨bs,bindS⟩ := Callee.read_binding baseV
  have namesV : distinct (v.frame.buffers.map (·.name)) = true := by
    rw [actual.variant.frame,c.variantEffect.1,c.sync.variantFrame]
    exact o.entries.variantBufferDistinct
  have beforeV := c.variantEffect.trans res.variantEffect
  have beforeF := c.frozenEffect.trans res.frozenEffect
  have beforeContract := Callee.contract_of_effect c.sync.contract (by decide)
    (show WritableFootprint shapeProgram o.av (fun _ => False) from fun _ h => h.elim) beforeV
  have beforePools := Callee.poolsReady_of_effect c.sync.pools c.sync.contract
    (show WritableFootprint shapeProgram o.av (fun _ => False) from fun _ h => h.elim) beforeV
  have storageV : InputContract lexerS3 o.av v.state.mem := by rw [←input_contract_eq]; exact beforeContract
  obtain ⟨u,_,liveU,frameU,callersU,todoU,stateV,readsV,memU,initU,pathV,effectV,traceV⟩ :=
    variant_emit_call o.av v s (.local "kind@1773") (.local "begin@1610") (.local "i@1393") ScanValues.Column.value
      ⟨"lexer.lsr",185,5,[]⟩ c.kind b.cursor c.next (b.cursor-b.current.base+1) remaining liveV
      res.variantTokens namesV storageV res.variantBounds inputV.append.1
      kindV beginV nextV colV
      ⟨[.scalar bk.root],by simp [Showcase.FragmentV1.reads,bindK,overlap,Bind.bind,Except.bind,Pure.pure,Except.pure],by rfl⟩
      ⟨[.scalar bb.root],by simp [Showcase.FragmentV1.reads,bindB,overlap,Bind.bind,Except.bind,Pure.pure,Except.pure],by rfl⟩
      ⟨[.scalar bn.root],by simp [Showcase.FragmentV1.reads,bindN,overlap,Bind.bind,Except.bind,Pure.pure,Except.pure],by rfl⟩
      ⟨[.scalar bb.root,.scalar bs.root],by simp [Showcase.FragmentV1.reads,ScanValues.Column.value,ScanValues.Column.difference,
        bindB,bindS,overlap,Bind.bind,Except.bind,Pure.pure,Except.pure],by rfl⟩
      todoV
  have footprintEq : TokenRange o.af s.ntok (if s.nref = 0 then 1 else 0) =
      TokenRange o.av s.ntok (if s.nref = 0 then 1 else 0) := by simp only [TokenRange,o.same.2.1]
  rw [←footprintEq] at effectV
  have traceV' : ScanMemory.Trace v.state u.state (ScanMemory.emitWrites o.af s c.kind b.cursor c.next (b.cursor-b.current.base+1)) := by
    simpa only [ScanMemory.emitWrites,ScanMemory.tokenWrites,tokenAddress,←o.same.2.1] using traceV
  have paired : PairedPath o f v t u := ⟨pathF,pathV,_,traceF,traceV'⟩
  have finalMemory : PublicEqual (Public o.af) t u := by
    intro addr visible
    obtain ⟨memory,initialized⟩ := res.memory addr visible
    exact ScanMemory.traces_agree traceF traceV' memory initialized
  have cursorF : Inputs t [("i@1393",u64 c.next)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact (readsF "i@1393" (by decide)).trans (inputF ("i@1393",u64 c.next) (by simp [ScanSplit.Commit.extras]))
  have cursorV : Inputs u [("i@1393",u64 c.next)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact (readsV "i@1393" (by decide)).trans nextV
  have badF : Inputs t [("bad_col@1360",u32 (b.cursor-o.initial.base+1))] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact (readsF "bad_col@1360" (by decide)).trans (inputF ("bad_col@1360",u32 (b.cursor-o.initial.base+1)) (by simp [ScanSplit.Commit.extras]))
  have badV : Inputs u [("bad_col@1360",u32 (b.cursor-o.initial.base+1))] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact (readsV "bad_col@1360" (by decide)).trans (inputV ("bad_col@1360",u32 (b.cursor-o.initial.base+1)) (by simp [ScanSplit.Commit.extras]))
  have endT : Inputs t [("end@1289",u64 o.finish)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact (readsF "end@1289" (by decide)).trans (inputF ("end@1289",u64 o.finish) (by simp [ScanSplit.Commit.extras]))
  have finalStateF : Inputs t ((completedToken b.current c.kind c.depth).values "s@1319") := stateF
  have finalStateV : Inputs u ((completedToken b.current c.kind c.depth).values "s@1319") := stateV
  have srcT := source_of_immutable res.source effectF.1 effectF.2.2.2.2.2.1 pathF.immutable
  have tokT := tokens_of_immutable res.tokens effectF.1 effectF.2.2.2.2.2.1 pathF.immutable
  have poolT := pool_of_immutable res.pool effectF.1 effectF.2.2.2.2.2.1 pathF.immutable
  obtain ⟨invariant,flags⟩ := scan_invariant_after_token o.af c.beforeF t o.initial b.current
    o.start o.finish b.cursor c.next o.available c.kind c.depth (b.cursor-o.initial.base+1)
    fullInv scanFlags initialBounds.1 advance nextBound depthBound kindBound
    srcT tokT poolT (finalStateF.join cursorF) badF (by omega) (by omega) prefixT
  have narrowTarget : WritableFootprint shapeProgram o.av (TokenRange o.af s.ntok (if s.nref = 0 then 1 else 0)) := by
    rw [footprintEq]
    apply token_writable_footprint
    obtain ⟨_,_,_,creditV,_,_,_,_,_,spaceV⟩ := res.variantBounds
    change Credit o.av s.ntok remaining at creditV
    change s.nref = 0 → 1 ≤ remaining at spaceV
    have paid := creditV.1
    have capacity := creditV.2
    by_cases zero : s.nref = 0 <;> simp only [zero,ite_true,ite_false]
    · have := spaceV zero; omega
    · have := creditV.1; have := creditV.2; omega
  have poolsU := Callee.poolsReady_of_effect beforePools beforeContract narrowTarget effectV
  have contractU := Hoare.CoreRules.input_contract_preserved beforeContract (by decide) pathV.immutable
  have allF : Effect LaserFragment.fn_934 c.beforeF t (scanWrites o.af o.initial o.start o.finish) scanMutable :=
    (beforeF.weaken (fun _ h => h.elim)).trans ((effectF.weaken res.included).allow_mutable (by simp [scanMutable]))
  have allV : Effect shapeScan c.beforeV u (scanWrites o.af o.initial o.start o.finish) scanMutable :=
    (beforeV.weaken (fun _ h => h.elim)).trans ((effectV.weaken res.included).allow_mutable (by simp [scanMutable]))
  have immutableF : ImmutablePreserved lexerS3 o.af c.beforeF.state.mem t.state.mem := by
    have mem : f.state.mem = c.beforeF.state.mem := funext fun addr => (beforeF.2.2.2.2.1 addr (by simp)).1
    rw [←mem]; exact pathF.immutable
  have immutableV : ImmutablePreserved shapeProgram o.av c.beforeV.state.mem u.state.mem := by
    have mem : v.state.mem = c.beforeV.state.mem := funext fun addr => (beforeV.2.2.2.2.1 addr (by simp)).1
    rw [←mem]; exact pathV.immutable
  have sync := sync_after_token_effects c.sync allF allV invariant
    ⟨flags,by intro impossible; change b.current.seen+1 = 0 at impossible; omega⟩ endT cursorV finalMemory
    immutableF immutableV contractU poolsU (by
      intro name member
      simp only [scanMutable,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl | rfl | rfl | rfl
      · exact (finalStateF ("s@1319.ntok",u64 (completedToken b.current c.kind c.depth).ntok) (by simp [LexState.values])).trans
          (finalStateV ("s@1319.ntok",u64 (completedToken b.current c.kind c.depth).ntok) (by simp [LexState.values])).symm
      · exact (finalStateF ("s@1319.depth",u64 (completedToken b.current c.kind c.depth).depth) (by simp [LexState.values])).trans
          (finalStateV ("s@1319.depth",u64 (completedToken b.current c.kind c.depth).depth) (by simp [LexState.values])).symm
      · exact (finalStateF ("s@1319.seen",u64 (completedToken b.current c.kind c.depth).seen) (by simp [LexState.values])).trans
          (finalStateV ("s@1319.seen",u64 (completedToken b.current c.kind c.depth).seen) (by simp [LexState.values])).symm
      · exact (finalStateF ("s@1319.first",u32 (completedToken b.current c.kind c.depth).first) (by simp [LexState.values])).trans
          (finalStateV ("s@1319.first",u32 (completedToken b.current c.kind c.depth).first) (by simp [LexState.values])).symm
      · exact (finalStateF ("s@1319.second",u32 (completedToken b.current c.kind c.depth).second) (by simp [LexState.values])).trans
          (finalStateV ("s@1319.second",u32 (completedToken b.current c.kind c.depth).second) (by simp [LexState.values])).symm
      · exact (badF ("bad_col@1360",u32 (b.cursor-o.initial.base+1)) (by simp)).trans (badV ("bad_col@1360",u32 (b.cursor-o.initial.base+1)) (by simp)).symm)
  exact ⟨t,u,paired,sync,todoT,todoU⟩

#print axioms execution
end S4Shape.V2.ScanJoint.Sites.Emit
