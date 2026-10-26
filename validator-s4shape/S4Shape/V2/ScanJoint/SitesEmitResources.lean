import S4Shape.V2.ScanJoint.SitesEmitPrefix

-- @ref LLP 0002.003#118-s4-the-route — derive emit bounds and source resources from the unchanged S3 candidate invariant and its actual no-write prefix.
namespace S4Shape.V2.ScanJoint.Sites.Emit
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules
open Simple S4Shape.EmitProof
open ScanProgress (BodyPoint LoadedPoint)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

structure Resources (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (c : CandidatePoint o b r) (f v : Config) : Prop where
  frozenEffect : Effect LaserFragment.fn_934 c.frozen f (fun _ => False) scanMutable
  variantEffect : Effect shapeScan c.variant v (fun _ => False) scanMutable
  source : Source o.af f
  tokens : Tokens o.af f
  pool : Pool o.af f
  prefix_ : TokenPrefix o.af f b.current.ntok
  bounds : EmitBounds o.af (ScanSplit.Commit.preEmit b.current c.kind c.depth)
    c.kind b.cursor c.next (b.cursor-b.current.base+1) (o.available-(b.current.ntok-o.initial.ntok))
  variantBounds : EmitBounds o.av (ScanSplit.Commit.preEmit b.current c.kind c.depth)
    c.kind b.cursor c.next (b.cursor-b.current.base+1) (o.available-(b.current.ntok-o.initial.ntok))
  memory : PublicEqual (Public o.af) f v
  variantTokens : v.frame.buffer "toks" = .ok (Simple.tokenBuffer o.av)
  included : ∀ addr, TokenRange o.af b.current.ntok (if b.current.nref = 0 then 1 else 0) addr →
    scanWrites o.af o.initial o.start o.finish addr

theorem resources (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (c : CandidatePoint o b r) (actual : PairedPath o c.frozen c.variant f v)
    (todoF : f.todo = .stmt Scan.emissionStatement :: Identifier.tailTasks false o b)
    (todoV : v.todo = .stmt ScanValues.Commit.emitStatement :: Identifier.tailTasks true o b) : Resources o b r c f v := by
  have effects := emit_prefix_effects o b r c actual todoF todoV
  obtain ⟨inv,flags,initialBounds,liveF,src,tokens,pool,prefix_,advance,nextBound,kindBound,depthBound,inputsF⟩ := c.candidate
  have fullInv := inv
  obtain ⟨oldSrc,oldTokens,oldPool,bounded,startBound,cursorBound,finishBound,nref,line,base,
    seen,depthCharge,count,oldInputs,oldBad,oldPrefix,credit,room,tail⟩ := inv
  have maxInput : o.af.n ≤ 16777214 := src.1.1.1
  have initialDepth := initialBounds.1
  have initialBase := initialBounds.2
  have memF : f.state.mem = c.frozen.state.mem := funext fun addr => (effects.1.2.2.2.2.1 addr (by simp)).1
  have initF : f.state.initialized = c.frozen.state.initialized := funext fun addr => (effects.1.2.2.2.2.1 addr (by simp)).2
  have allF := c.frozenEffect.trans effects.1
  have allV := c.variantEffect.trans effects.2
  have beforeMemory : PublicEqual (Public o.af) f v := by
    intro addr visible
    obtain ⟨left,leftInit⟩ := allF.2.2.2.2.1 addr (by simp)
    obtain ⟨right,rightInit⟩ := allV.2.2.2.2.1 addr (by simp)
    simpa only [left,leftInit,right,rightInit] using c.sync.memory addr visible
  obtain ⟨completedBounded,afterSeen,afterDepth⟩ := completed_token_bounded o.af o.initial b.current
    o.start o.finish b.cursor c.next c.kind c.depth bounded nref initialDepth startBound advance nextBound finishBound
    seen depthCharge depthBound kindBound credit room
  have sBounded : (ScanSplit.Commit.preEmit b.current c.kind c.depth).Bounded o.af := by
    rcases completedBounded with ⟨ntokBound,nrefBound,depthLimit,lineLimit,baseLimit,seenLimit,firstLimit,secondLimit⟩
    exact ⟨bounded.1,nrefBound,depthLimit,lineLimit,baseLimit,seenLimit,firstLimit,secondLimit⟩
  have bounds : EmitBounds o.af (ScanSplit.Commit.preEmit b.current c.kind c.depth)
      c.kind b.cursor c.next (b.cursor-b.current.base+1) (o.available-(b.current.ntok-o.initial.ntok)) :=
    ⟨src.1.1.1,tokens.1.1.2.2.1,sBounded,credit,kindBound,by omega,by omega,by omega,by omega,fun _ => by omega⟩
  have boundsV : EmitBounds o.av (ScanSplit.Commit.preEmit b.current c.kind c.depth)
      c.kind b.cursor c.next (b.cursor-b.current.base+1) (o.available-(b.current.ntok-o.initial.ntok)) := by
    simpa only [EmitBounds,LexState.Bounded,Credit,←o.same.2.2.2.2.1,←o.same.2.2.2.2.2.1] using bounds
  have targetTokens : v.frame.buffer "toks" = .ok (Simple.tokenBuffer o.av) := by
    have pair := o.entries.buffers ⟨"toks","Token",true⟩ (by decide)
    rw [allV.1,c.sync.variantFrame,←pair]
    have atOrigin := c.sync.frozenInv.2.1.2
    rw [c.sync.frozenFrame] at atOrigin
    rw [atOrigin]
    simp only [Simple.tokenBuffer,o.same.2.1,o.same.2.2.2.2.2.1]
  refine ⟨effects.1,effects.2,
    source_of_same_bytes src effects.1.1 memF initF,
    tokens_of_same_bytes tokens effects.1.1 memF initF,
    pool_of_same_bytes pool effects.1.1 memF initF,
    tokenPrefix_of_same_bytes prefix_ memF initF,bounds,boundsV,beforeMemory,targetTokens,?_⟩
  intro addr wrote
  by_cases enabled : b.current.nref = 0
  · have initialEnabled : o.initial.nref = 0 := by omega
    have charge : b.current.ntok-o.initial.ntok ≤ b.cursor-o.start := by simp [initialEnabled] at count; omega
    exact scan_emit_subrange o.af o.initial.ntok o.start b.cursor o.finish b.current.ntok startBound
      (by omega) charge (by omega) addr (by simpa [enabled] using wrote)
  · simp [enabled,TokenRange,ByteRange] at wrote
    omega

#print axioms resources
end S4Shape.V2.ScanJoint.Sites.Emit
