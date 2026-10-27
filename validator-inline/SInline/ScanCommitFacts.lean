import S4Shape.V2.ScanJoint.SitesEmitResources
import SInline.ScanRelation

-- @ref LLP 0002.003#118-s4-the-route — recover unchanged source commit resources using V2's existing joint candidate, without re-proving its invariant.
namespace SInline.ScanCommitFacts
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2 S4Shape.V2.ScanJoint
open S4Shape.V2.ScanProgress (BodyPoint LoadedPoint Path)
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

structure Prepared (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b) (c : CandidatePoint o b r) where
  frozen : Config
  variant : Config
  path : PairedPath o c.frozen c.variant frozen variant
  liveF : LiveFrame LaserFragment.fn_934 frozen
  liveV : LiveFrame shapeScan variant
  readsF : Inputs frozen ((ScanSplit.Commit.preEmit b.current c.kind c.depth).values "s@1319" ++
    ScanSplit.Commit.extras c.next b.cursor o.finish c.kind (b.cursor-o.initial.base+1) ++
    ScanSplit.Commit.args c.kind b.cursor c.next b.current.base)
  readsV : Inputs variant ((ScanSplit.Commit.preEmit b.current c.kind c.depth).values "s@1319" ++
    ScanSplit.Commit.extras c.next b.cursor o.finish c.kind (b.cursor-o.initial.base+1))
  todoF : frozen.todo = .stmt Scan.emissionStatement :: Identifier.tailTasks false o b
  todoV : variant.todo = .stmt ScanValues.Commit.emitStatement :: Identifier.tailTasks true o b
  resources : Sites.Emit.Resources o b r c frozen variant

theorem prepare (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b) (c : CandidatePoint o b r) :
    Nonempty (Prepared o b r c) := by
  obtain ⟨inv,flags,initialBounds,liveF,src,tokens,pool,prefix_,advance,nextBound,kindBound,depthBound,inputsF⟩ := c.candidate
  obtain ⟨oldSrc,oldTokens,oldPool,bounded,startBound,cursorBound,finishBound,nref,line,base,
    seen,depthCharge,count,oldInputs,oldBad,oldPrefix,credit,room,tail⟩ := inv
  have maxInput : o.af.n ≤ 16777214 := src.1.1.1
  have initialDepth := initialBounds.1
  have initialBase := initialBounds.2
  have liveV := Split.live_after c.sync.variantLive c.variantEffect
  obtain ⟨f,prefixF,afterF,frameF,localF,readF,todoF⟩ := ScanSplit.Commit.prepare o.af c.frozen o.initial b.current
    o.start o.finish b.cursor c.next c.kind c.depth (Identifier.tailTasks false o b) liveF inputsF
    (by omega) (by omega) (by omega) (by omega) c.frozenTodo
  obtain ⟨v,prefixV,afterV,frameV,localV,readV,todoV⟩ := ScanValues.Commit.prepare o.av c.variant o.initial b.current
    b.cursor c.next o.finish c.kind c.depth (Identifier.tailTasks true o b) liveV c.variantInputs
    (by omega) (by omega) (by omega) (by omega) c.variantTodo
  have protects (name : Name) (formal : name ∈ LaserFragment.fn_934.params.flatMap paramNames)
      (fixed : name ∉ scanMutable) : name ∈ ScanSplit.Commit.keep := by
    simp only [Scan.scan_params,paramNames,List.flatMap_cons,List.flatMap_nil,List.cons_append,
      List.nil_append,List.append_assoc,List.mem_cons,List.mem_nil_iff,or_false] at formal
    rcases formal with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
      simp_all [scanMutable,ScanSplit.Commit.keep,Scan.scanKeep,Scan.scanReadonly]
  have effectF : Effect LaserFragment.fn_934 c.frozen f (fun _ => False) scanMutable :=
    effect_of_local_except liveF frameF prefixF.effect.2.1 localF protects
  have effectV : Effect shapeScan c.variant v (fun _ => False) scanMutable :=
    effect_of_local_except liveV frameV prefixV.callers localV
      (by intro name formal fixed; apply protects name; rwa [ScanProgress.params_eq] at formal; exact fixed)
  have pathF : Path lexerS3 o.af c.frozen f :=
    ⟨prefixF.count,prefixF.steps,prefixF.safe,prefixF.immutable,frameF,prefixF.effect.2.1⟩
  have paired := paired_read pathF prefixV effectF effectV
  exact ⟨⟨f,v,paired,afterF,afterV,readF,readV,todoF,todoV,
    Sites.Emit.resources o b r c paired todoF todoV⟩⟩

#print axioms prepare
end SInline.ScanCommitFacts
