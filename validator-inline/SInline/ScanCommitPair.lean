import SInline.ScanCandidate
import SInline.ScanCommitTarget
import SInline.ScanFrozenEmitModel
import S4Shape.EmitModels

-- @ref LLP 0002.003#118-s4-the-route — pair the frozen summary with the actual cloned commit and restore the reused joint invariant once for all token arms.
namespace SInline.ScanCommitPair
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules
open S4Shape S4Shape.EmitProof S4Shape.V2.ScanProgress
open S4Shape.V2.ScanJoint.Identifier
open S4Shape.V2.ScanJoint.Sites.Emit
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false

theorem execute (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (b : ScanBody.Point o entry) (r : ScanLoaded.Point o entry b)
    (c : ScanCandidate.Point o entry b r) :
    ∃ t u, ScanRelation.PairedPath o c.logical.frozen c.actual t u ∧
      Sync o t (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state u)
        (completedToken b.logical.current c.logical.kind c.logical.depth) c.logical.next ∧
      LiveFrame inlineScan u ∧
      Effect inlineScan entry u (scanWrites o.af o.initial o.start o.finish) scanMutable ∧
      t.todo = tailTasks false o b.logical ∧
      u.todo = ScanCode.marker o.finish b.logical.cursor (ScanCode.tail entry) := by
  obtain ⟨prepared⟩ := ScanCommitFacts.prepare o b.logical r.logical c.logical
  let res := prepared.resources
  obtain ⟨fullInv,scanFlags,initialBounds,liveC,srcC,tokC,poolC,prefixC,advance,nextBound,kindLimit,depthBound,inputsC⟩ := c.logical.candidate
  have invariantBefore := fullInv
  obtain ⟨oldSrc,oldTokens,oldPool,boundedBefore,startBound,cursorBefore,finishLimit,nref,line,base,
    seen,depthCharge,count,oldInputs,oldBad,oldPrefix,creditBefore,room,tail⟩ := invariantBefore
  let s := ScanSplit.Commit.preEmit b.logical.current c.logical.kind c.logical.depth
  let remaining := o.available-(b.logical.current.ntok-o.initial.ntok)
  obtain ⟨hn,hcap,bounded,credit,kindBound,ordered,finishBound,colLower,colUpper,space⟩ := res.bounds
  obtain ⟨t,pathF,liveT,effectF,stateF,prefixT,readsF,todoT,traceF⟩ := Frozen.call o.af prepared.frozen s
    c.logical.kind b.logical.cursor c.logical.next (b.logical.cursor-b.logical.current.base+1) remaining
    prepared.liveF prepared.readsF.append.1.append.1 prepared.readsF.append.2 res.tokens bounded res.prefix_
    credit kindBound ordered finishBound colLower colUpper space prepared.todoF
  have sourceModel := ScanFrozenEmitModel.bytes o.af prepared.frozen t s c.logical.kind b.logical.cursor
    c.logical.next (b.logical.cursor-b.logical.current.base+1) remaining res.tokens prepared.resources.bounds traceF
  have oldContract := Callee.contract_of_effect c.logical.sync.contract (by decide)
    (show Callee.WritableFootprint S4Shape.V2.shapeProgram o.av (fun _ => False) from fun _ h => h.elim)
    c.logical.variantEffect
  rw [c.projected] at oldContract
  have storage : InputContract lexerS3 o.av c.actual.state.mem := by
    rw [←S4Shape.V2.input_contract_eq]
    exact oldContract
  have targetTokens : c.actual.frame.buffer "toks" = .ok (Simple.tokenBuffer o.av) := by
    have law := res.variantTokens
    rw [prepared.path.variant.frame,c.projected] at law
    exact law
  have tokens : S4Shape.V2.EmitProof.VTokens o.av c.actual := ⟨oldContract,targetTokens⟩
  have maxInput : o.af.n ≤ 16777214 := srcC.1.1.1
  obtain ⟨u,pathV,liveU,effectV,todoU,keptV,stateV,memU,initU⟩ := ScanCommitTarget.execute o.av c.actual o.initial
    b.logical.current b.logical.cursor c.logical.next o.finish c.logical.kind c.logical.depth remaining
    (ScanCode.marker o.finish b.logical.cursor (ScanCode.tail entry)) c.live tokens (ScanCandidate.inputs c)
    (by omega) (by omega) (by have := initialBounds.2; omega) (by omega) res.variantBounds c.actualTodo
  have footprintEq : TokenRange o.af b.logical.current.ntok (if b.logical.current.nref = 0 then 1 else 0) =
      TokenRange o.av b.logical.current.ntok (if b.logical.current.nref = 0 then 1 else 0) := by
    simp only [TokenRange,o.same.2.1]
  rw [←footprintEq] at effectV
  have sameBefore : PublicEqual (Public o.af) prepared.frozen c.actual := by
    intro addr visible
    obtain ⟨m,i⟩ := ScanCandidate.memory c addr visible
    obtain ⟨mf,if_⟩ := res.frozenEffect.2.2.2.2.1 addr (by simp)
    exact ⟨mf.trans m,if_.trans i⟩
  have memory : PublicEqual (Public o.af) t u := by
    intro addr visible
    have self := emit_models_agree o.af o.af prepared.frozen prepared.frozen s c.logical.kind b.logical.cursor
      c.logical.next (b.logical.cursor-b.logical.current.base+1) rfl (fun _ _ => ⟨rfl,rfl⟩) addr visible
    have cross := emit_models_agree o.af o.av prepared.frozen c.actual s c.logical.kind b.logical.cursor
      c.logical.next (b.logical.cursor-b.logical.current.base+1) o.same.2.1 sameBefore addr visible
    exact ⟨(congrFun sourceModel.1 addr).trans (self.1.symm.trans (cross.1.trans (congrFun memU addr).symm)),
      (congrFun sourceModel.2 addr).trans (self.2.symm.trans (cross.2.trans (congrFun initU addr).symm))⟩
  have currentF : Inputs t ((completedToken b.logical.current c.logical.kind c.logical.depth).values "s@1319") := stateF
  have currentV : Inputs u ((completedToken b.logical.current c.logical.kind c.logical.depth).values "s@1319") := stateV
  have cursorF : Inputs t [("i@1393",u64 c.logical.next)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact (readsF "i@1393" (by decide)).trans (prepared.readsF ("i@1393",u64 c.logical.next)
      (by simp [ScanSplit.Commit.extras]))
  have cursorV : Inputs u [("i@1393",u64 c.logical.next)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact (keptV "i@1393" (by decide +kernel) (by decide +kernel) (by decide)).trans
      (ScanCandidate.inputs c ("i@1393",u64 c.logical.next) (by simp [ScanSplit.Commit.extras]))
  have badF : Inputs t [("bad_col@1360",u32 (b.logical.cursor-o.initial.base+1))] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact (readsF "bad_col@1360" (by decide)).trans (prepared.readsF ("bad_col@1360",u32 (b.logical.cursor-o.initial.base+1))
      (by simp [ScanSplit.Commit.extras]))
  have badV : Inputs u [("bad_col@1360",u32 (b.logical.cursor-o.initial.base+1))] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact (keptV "bad_col@1360" (by decide +kernel) (by decide +kernel) (by decide)).trans
      (ScanCandidate.inputs c ("bad_col@1360",u32 (b.logical.cursor-o.initial.base+1)) (by simp [ScanSplit.Commit.extras]))
  have endT : Inputs t [("end@1289",u64 o.finish)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact (readsF "end@1289" (by decide)).trans (prepared.readsF ("end@1289",u64 o.finish)
      (by simp [ScanSplit.Commit.extras]))
  have srcT := source_of_immutable res.source effectF.1 effectF.2.2.2.2.2.1 pathF.immutable
  have tokT := tokens_of_immutable res.tokens effectF.1 effectF.2.2.2.2.2.1 pathF.immutable
  have poolT := pool_of_immutable res.pool effectF.1 effectF.2.2.2.2.2.1 pathF.immutable
  obtain ⟨invariant,flags⟩ := scan_invariant_after_token o.af c.logical.beforeF t o.initial b.logical.current
    o.start o.finish b.logical.cursor c.logical.next o.available c.logical.kind c.logical.depth (b.logical.cursor-o.initial.base+1)
    fullInv scanFlags initialBounds.1 advance nextBound depthBound kindBound
    srcT tokT poolT (currentF.join cursorF) badF (by omega) (by omega) prefixT
  have localF : Effect LaserFragment.fn_934 c.logical.beforeF t (scanWrites o.af o.initial o.start o.finish) scanMutable :=
    ((c.logical.frozenEffect.trans res.frozenEffect).weaken (fun _ h => h.elim)).trans
      ((effectF.weaken res.included).allow_mutable (by simp [scanMutable]))
  have completeF := c.logical.sync.frozenEffect.trans localF
  have completeV := c.effect.trans (effectV.weaken res.included)
  have formals : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
      t.frame.read t.state name = u.frame.read u.state name := by
    intro name member
    by_cases mutable_ : name ∈ scanMutable
    · simp only [scanMutable,List.mem_cons,List.not_mem_nil,or_false] at mutable_
      rcases mutable_ with rfl | rfl | rfl | rfl | rfl | rfl
      · exact (currentF ("s@1319.ntok",u64 (completedToken b.logical.current c.logical.kind c.logical.depth).ntok) (by simp [LexState.values])).trans (currentV ("s@1319.ntok",u64 (completedToken b.logical.current c.logical.kind c.logical.depth).ntok) (by simp [LexState.values])).symm
      · exact (currentF ("s@1319.depth",u64 (completedToken b.logical.current c.logical.kind c.logical.depth).depth) (by simp [LexState.values])).trans (currentV ("s@1319.depth",u64 (completedToken b.logical.current c.logical.kind c.logical.depth).depth) (by simp [LexState.values])).symm
      · exact (currentF ("s@1319.seen",u64 (completedToken b.logical.current c.logical.kind c.logical.depth).seen) (by simp [LexState.values])).trans (currentV ("s@1319.seen",u64 (completedToken b.logical.current c.logical.kind c.logical.depth).seen) (by simp [LexState.values])).symm
      · exact (currentF ("s@1319.first",u32 (completedToken b.logical.current c.logical.kind c.logical.depth).first) (by simp [LexState.values])).trans (currentV ("s@1319.first",u32 (completedToken b.logical.current c.logical.kind c.logical.depth).first) (by simp [LexState.values])).symm
      · exact (currentF ("s@1319.second",u32 (completedToken b.logical.current c.logical.kind c.logical.depth).second) (by simp [LexState.values])).trans (currentV ("s@1319.second",u32 (completedToken b.logical.current c.logical.kind c.logical.depth).second) (by simp [LexState.values])).symm
      · exact (badF ("bad_col@1360",u32 (b.logical.cursor-o.initial.base+1)) (by simp)).trans (badV ("bad_col@1360",u32 (b.logical.cursor-o.initial.base+1)) (by simp)).symm
    · have prior : c.logical.variant.frame.read c.logical.variant.state name = c.actual.frame.read c.actual.state name := by
        rw [c.projected]
        exact PrivateProjection.named_read S4Shape.V2.shapeScan inlineScan c.actual entry.state scan_original_locals
          c.live.shape c.live.distinct name (ScanProjection.parameter_declarations name member)
      exact (localF.2.2.2.2.2.2.2.1 name member mutable_).trans
        ((c.logical.sync.formals name member).trans
          ((c.logical.variantEffect.2.2.2.2.2.2.2.1 name (by exact member) mutable_).symm.trans
            (prior.trans (effectV.2.2.2.2.2.2.2.1 name (by exact member) mutable_).symm)))
  have immutableF : ImmutablePreserved lexerS3 o.af o.frozen.state.mem t.state.mem := by
    have before : prepared.frozen.state.mem = c.logical.beforeF.state.mem := by
      funext addr
      exact (res.frozenEffect.2.2.2.2.1 addr (by simp)).1.trans
        (c.logical.frozenEffect.2.2.2.2.1 addr (by simp)).1
    have after := immutable_trans c.logical.sync.frozenImmutable (before ▸ pathF.immutable)
    exact after
  have sync := ScanSync.of_frozen o entry t u (completedToken b.logical.current c.logical.kind c.logical.depth)
    c.logical.next originFrame entryLive liveU liveT invariant
    ⟨flags,by intro impossible; change b.logical.current.seen+1 = 0 at impossible; omega⟩ endT
    completeF immutableF completeV formals cursorV memory
  have sourcePath := prepared.path.frozen.trans pathF
  exact ⟨t,u,⟨sourcePath,pathV,S4Shape.V2.RootMemory.CallLockstep.effect_bytes (effectV.weaken res.included)⟩,
    sync,liveU,completeV,todoT,todoU⟩

#print axioms execute
end SInline.ScanCommitPair
