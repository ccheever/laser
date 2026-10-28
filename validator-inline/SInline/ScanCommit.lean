import SInline.ScanCommitPair

-- @ref LLP 0002.003#118-s4-the-route — one shared actual commit/backedge returns every accepted token arm to V2's original joint Header.
namespace SInline.ScanCommit
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2.ScanProgress
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

theorem replay (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (b : ScanBody.Point o entry) (r : ScanLoaded.Point o entry b)
    (c : ScanCandidate.Point o entry b r) :
    ∃ h : ScanRelation.Header o entry,
      ScanRelation.PairedPath o c.logical.frozen c.actual h.logical.frozen h.actual ∧
      h.logical.cursor = c.logical.next ∧ b.logical.cursor < h.logical.cursor := by
  obtain ⟨t,u,path,sync,live,effect,todoF,todoV⟩ := ScanCommitPair.execute o entry originFrame entryLive b r c
  let tasksF := ScanSplit.headTasks (some [o.finish-b.logical.cursor]) (frozenTail o)
  let tasksV := headTasks (some [o.finish-b.logical.cursor]) (variantTail o)
  let tasksActual := ScanCode.headTasks (some [o.finish-b.logical.cursor]) (ScanCode.tail entry)
  let f := {t with todo := tasksF}
  let v := {u with todo := tasksActual}
  have lastF : Path lexerS3 o.af t f := Path.todoStep lexerS3 o.af t (by
    have next := step_loopNext lexerS3 {t with todo := frozenTail o}
      (prep := Scan.prep) (cond := Scan.condition) (ann := Scan.annotation) (body := Scan.body)
      (rank := [o.finish-b.logical.cursor])
    change step lexerS3 {t with todo := S4Shape.V2.ScanJoint.Identifier.tailTasks false o b.logical} = _ at next
    rwa [Split.restore_todo todoF] at next)
  have lastV : Path inlineProgram o.av u v := Path.todoStep inlineProgram o.av u (by
    have next := step_loopNext inlineProgram {u with todo := ScanCode.tail entry}
      (prep := ScanCode.prep) (cond := condition) (ann := annotation) (body := ScanCode.body)
      (rank := [o.finish-b.logical.cursor])
    change step inlineProgram {u with todo := ScanCode.marker o.finish b.logical.cursor (ScanCode.tail entry)} = _ at next
    rwa [Split.restore_todo todoV] at next)
  obtain ⟨_,_,_,_,_,_,_,_,advance,_⟩ := c.logical.candidate
  let logical : S4Shape.V2.ScanProgress.Header o :=
    ⟨f,ScanRelation.shadow entry v tasksV,completedToken b.logical.current c.logical.kind c.logical.depth,
      c.logical.next,some [o.finish-b.logical.cursor],sync.with_todo tasksF tasksV,rfl,rfl,
      Or.inr ⟨o.finish-b.logical.cursor,rfl,by have := sync.cursor_bound; omega⟩⟩
  let h : ScanRelation.Header o entry := ⟨logical,v,rfl,rfl,Split.live_todo live _,effect⟩
  exact ⟨h,path.trans ⟨lastF,lastV,ByteEffect.refl _ _⟩,rfl,advance⟩

#print axioms replay
end SInline.ScanCommit
