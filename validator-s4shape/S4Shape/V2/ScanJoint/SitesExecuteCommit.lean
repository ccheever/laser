import S4Shape.V2.ScanJoint.SitesEndpointInvocations
import S4Shape.V2.ScanJoint.SitesEmitRun

-- @ref LLP 0002.003#118-s4-the-route — reuse the joint scalar commit/back-edge assembly with actual emit execution in place of a total suspended-caller map.
namespace S4Shape.V2.ScanJoint.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress (Sync BodyPoint LoadedPoint Header Path)
def EmitExecution : Prop :=
  ∀ (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b) (c : CandidatePoint o b r) f v,
    PairedPath o c.frozen c.variant f v → LiveFrame LaserFragment.fn_934 f → LiveFrame shapeScan v →
    Inputs f ((ScanSplit.Commit.preEmit b.current c.kind c.depth).values "s@1319" ++
      ScanSplit.Commit.extras c.next b.cursor o.finish c.kind (b.cursor-o.initial.base+1) ++
      ScanSplit.Commit.args c.kind b.cursor c.next b.current.base) →
    Inputs v ((ScanSplit.Commit.preEmit b.current c.kind c.depth).values "s@1319" ++
      ScanSplit.Commit.extras c.next b.cursor o.finish c.kind (b.cursor-o.initial.base+1)) →
    f.todo = .stmt Scan.emissionStatement :: Identifier.tailTasks false o b →
    v.todo = .stmt ScanValues.Commit.emitStatement :: Identifier.tailTasks true o b →
    ∃ t u, PairedPath o f v t u ∧ AfterEmit o b r c t u

end S4Shape.V2.ScanJoint.Sites
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress (Sync BodyPoint LoadedPoint Header Path)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
theorem commit_pair_of_execution (emit : EmitRefines) (calls : Sites.EmitExecution)
    (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b) (c : CandidatePoint o b r) :
    ∃ h : Header o, PairedPath o c.frozen c.variant h.frozen h.variant ∧ b.cursor < h.cursor := by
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
  obtain ⟨t,u,called,sync,todoT,todoU⟩ := calls o b r c f v paired afterF afterV readF readV todoF todoV
  let tasksF := ScanSplit.headTasks (some [o.finish-b.cursor]) (ScanProgress.frozenTail o)
  let tasksV := ScanProgress.headTasks (some [o.finish-b.cursor]) (ScanProgress.variantTail o)
  have last : PairedPath o t u {t with todo := tasksF} {u with todo := tasksV} := todo_pair o t u
    (by
      have next := step_loopNext lexerS3 {t with todo := ScanProgress.frozenTail o}
        (prep := Scan.prep) (cond := Scan.condition) (ann := Scan.annotation) (body := Scan.body)
        (rank := [o.finish-b.cursor])
      change step lexerS3 {t with todo := Identifier.tailTasks false o b} = _ at next
      rwa [Split.restore_todo todoT] at next)
    (by
      have next := step_loopNext shapeProgram {u with todo := ScanProgress.variantTail o}
        (prep := ScanProgress.prep) (cond := ScanProgress.condition) (ann := ScanProgress.annotation)
        (body := ScanProgress.body) (rank := [o.finish-b.cursor])
      change step shapeProgram {u with todo := Identifier.tailTasks true o b} = _ at next
      rwa [Split.restore_todo todoU] at next)
  let h : Header o := ⟨{t with todo := tasksF},{u with todo := tasksV},
    completedToken b.current c.kind c.depth,c.next,some [o.finish-b.cursor],sync.with_todo tasksF tasksV,
    rfl,rfl,Or.inr ⟨o.finish-b.cursor,rfl,by have := sync.cursor_bound; omega⟩⟩
  exact ⟨h,paired.trans (called.trans last),advance⟩


#print axioms commit_pair_of_execution
end S4Shape.V2.ScanJoint
