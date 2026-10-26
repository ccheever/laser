import S4Shape.V2.ScanJoint.SitesExecuteRows

-- @ref LLP 0002.003#118-s4-the-route — identify any actual pre-emit checkpoint with the already proved scalar prefix, keeping its exact no-write effects.
namespace S4Shape.V2.ScanJoint.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress (BodyPoint LoadedPoint)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem emit_prefix_effects (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (c : CandidatePoint o b r) (actual : PairedPath o c.frozen c.variant f v)
    (todoF : f.todo = .stmt Scan.emissionStatement :: Identifier.tailTasks false o b)
    (todoV : v.todo = .stmt ScanValues.Commit.emitStatement :: Identifier.tailTasks true o b) :
    Effect LaserFragment.fn_934 c.frozen f (fun _ => False) scanMutable ∧
      Effect shapeScan c.variant v (fun _ => False) scanMutable := by
  obtain ⟨inv,flags,initialBounds,liveF,src,tokens,pool,prefix_,advance,nextBound,kindBound,depthBound,inputsF⟩ := c.candidate
  obtain ⟨oldSrc,oldTokens,oldPool,bounded,startBound,cursorBound,finishBound,nref,line,base,
    seen,depthCharge,count,oldInputs,oldBad,oldPrefix,credit,room,tail⟩ := inv
  have maxInput : o.af.n ≤ 16777214 := src.1.1.1
  have initialDepth := initialBounds.1
  have initialBase := initialBounds.2
  have liveV := Split.live_after c.sync.variantLive c.variantEffect
  obtain ⟨t,prefixF,afterF,frameF,localF,readF,pendingF⟩ := ScanSplit.Commit.prepare o.af c.frozen o.initial b.current
    o.start o.finish b.cursor c.next c.kind c.depth (Identifier.tailTasks false o b) liveF inputsF
    (by omega) (by omega) (by omega) (by omega) c.frozenTodo
  obtain ⟨u,prefixV,afterV,frameV,localV,readV,pendingV⟩ := ScanValues.Commit.prepare o.av c.variant o.initial b.current
    b.cursor c.next o.finish c.kind c.depth (Identifier.tailTasks true o b) liveV c.variantInputs
    (by omega) (by omega) (by omega) (by omega) c.variantTodo
  have protects (name : Name) (formal : name ∈ LaserFragment.fn_934.params.flatMap paramNames)
      (fixed : name ∉ scanMutable) : name ∈ ScanSplit.Commit.keep := by
    simp only [Scan.scan_params,paramNames,List.flatMap_cons,List.flatMap_nil,List.cons_append,
      List.nil_append,List.append_assoc,List.mem_cons,List.mem_nil_iff,or_false] at formal
    rcases formal with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
      simp_all [scanMutable,ScanSplit.Commit.keep,Scan.scanKeep,Scan.scanReadonly]
  have sameF : f = t := paths_same_continuation actual.frozen.steps prefixF.steps (todoF.trans pendingF.symm)
    (actual.frozen.callers.trans prefixF.effect.2.1.symm)
  have sameV : v = u := paths_same_continuation actual.variant.steps prefixV.steps (todoV.trans pendingV.symm)
    (actual.variant.callers.trans prefixV.callers.symm)
  refine ⟨sameF ▸ effect_of_local_except liveF frameF prefixF.effect.2.1 localF protects,?_⟩
  rw [sameV]
  exact effect_of_local_except liveV frameV prefixV.callers localV
    (by intro name formal fixed; apply protects name; rwa [ScanProgress.params_eq] at formal; exact fixed)

#print axioms emit_prefix_effects
end S4Shape.V2.ScanJoint.Sites
