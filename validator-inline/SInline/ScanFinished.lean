import SInline.ScanAdmission
import SInline.ScanCommentRoute
import S4Shape.Cells

-- @ref LLP 0002.003#118-s4-the-route — scanner exits retain actual inline formal reads and effects, not just the projected V2 state.
namespace SInline.ScanFinished
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2.ScanProgress
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

structure Finished (o : S4Shape.V2.ScanProgress.Origin) (entry f v : Config) : Prop where
  returns : ∃ code restF restV,
    f.todo = .stmt (.ret [.lit (u32 code)]) :: restF ∧
    v.todo = .stmt (.ret [.lit (u32 code)]) :: restV
  memory : S4Shape.PublicEqual (S4Shape.Public o.af) f v
  formals : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
    f.frame.read f.state name = v.frame.read v.state name
  frozenEffect : Effect LaserFragment.fn_934 o.frozen f (scanWrites o.af o.initial o.start o.finish) scanMutable
  variantEffect : Effect inlineScan entry v (scanWrites o.af o.initial o.start o.finish) scanMutable

theorem of_sync (o : S4Shape.V2.ScanProgress.Origin) (entry f v : Config)
    (sync : Sync o f (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state v) current cursor)
    (live : LiveFrame inlineScan v)
    (effect : Effect inlineScan entry v (scanWrites o.af o.initial o.start o.finish) scanMutable)
    (returns : ∃ code restF restV,
      f.todo = .stmt (.ret [.lit (u32 code)]) :: restF ∧
      v.todo = .stmt (.ret [.lit (u32 code)]) :: restV) : Finished o entry f v := by
  refine ⟨returns,sync.memory,?_,sync.frozenEffect,effect⟩
  intro name member
  exact (sync.formals name member).trans
    (PrivateProjection.named_read S4Shape.V2.shapeScan inlineScan v entry.state scan_original_locals
      live.shape live.distinct name (ScanProjection.parameter_declarations name member))

theorem natural (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (h : ScanRelation.Header o entry) (outside : ¬h.logical.cursor < o.finish) :
    ∃ f v, ScanRelation.PairedPath o h.logical.frozen h.actual f v ∧ Finished o entry f v := by
  obtain ⟨f,pathF,sync,todoF⟩ := ScanAdmission.frozen_admission o h.logical
  let v := {h.actual with todo := ScanCode.tail entry}
  have pathV : Path inlineProgram o.av h.actual v := by
    simpa only [outside,ite_false] using ScanHeader.target_admission o entry h
  have todoF' : f.todo = frozenTail o := by simpa only [outside,ite_false] using todoF
  have projectedSync : Sync o f
      (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state v)
      h.logical.current h.logical.cursor := by
    have law := sync.with_todo f.todo v.todo
    rw [h.projected] at law
    exact law
  exact ⟨f,v,⟨pathF,pathV,ByteEffect.refl _ _⟩,
    of_sync o entry f v projectedSync (Split.live_todo h.live _) h.effect
      ⟨0,o.frozen.todo,entry.todo,todoF',rfl⟩⟩

#print axioms natural
#print axioms of_sync

theorem comment (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (b : ScanBody.Point o entry)
    (selected : S4Shape.V2.ScanProgress.Comment
      (byteAt o.af b.logical.frozen.state.mem b.logical.cursor)
      (byteAt o.af b.logical.frozen.state.mem (b.logical.cursor+1))) :
    ∃ f v, ScanRelation.PairedPath o b.logical.frozen b.actual f v ∧ Finished o entry f v := by
  obtain ⟨f,v,path,_,_,todoF,todoV,sync,effect⟩ :=
    ScanCommentRoute.comment o entry originFrame entryLive b selected
  have live := entryLive.after effect.1 effect.2.1 effect.2.2.1 effect.2.2.2.1
  exact ⟨f,v,path,of_sync o entry f v sync live effect
    ⟨0,o.frozen.todo,entry.todo,todoF,todoV⟩⟩

#print axioms comment
end SInline.ScanFinished
