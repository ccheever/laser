import SInline.ScanRows
import SInline.ScanInitialization

-- @ref LLP 0002.003#118-s4-the-route — one decreasing-cursor induction reuses V2's logical Header with actual inline execution paths.
namespace SInline.ScanLoop
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open S4Shape.V2.ScanProgress
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

theorem body_result (rows : ScanRows.Rows) (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (b : ScanBody.Point o entry) : ScanRows.BodyResult o entry b := by
  let byte := byteAt o.af b.logical.frozen.state.mem b.logical.cursor
  let next := byteAt o.af b.logical.frozen.state.mem (b.logical.cursor+1)
  by_cases white : spaceByte byte = true
  · obtain ⟨h,path,larger⟩ := ScanWhiteRoute.whitespace o entry originFrame entryLive b white
    exact Or.inr ⟨h,path,by omega⟩
  · have nonwhite : spaceByte byte = false := Bool.eq_false_iff.mpr white
    by_cases comment_ : byte = 47 ∧ next = 47
    · exact Or.inl (ScanFinished.comment o entry originFrame entryLive b ⟨nonwhite,comment_⟩)
    · by_cases digit : digitByte byte = true
      · exact rows.decimal o entry originFrame entryLive b ⟨nonwhite,comment_,digit⟩
      · by_cases quoted : ScanSplit.QuotedColor byte
        · exact rows.quoted o entry originFrame entryLive b ⟨nonwhite,comment_,quoted⟩
        · exact rows.identifier o entry originFrame entryLive b ⟨nonwhite,comment_,Bool.eq_false_iff.mpr digit,
            fun h => quoted (Or.inl h),fun h => quoted (Or.inr (Or.inl h)),fun h => quoted (Or.inr (Or.inr h))⟩

theorem header_result (rows : ScanRows.Rows) (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (h : ScanRelation.Header o entry) :
    (∃ f v, ScanRelation.PairedPath o h.logical.frozen h.actual f v ∧ ScanFinished.Finished o entry f v) ∨
    ∃ next : ScanRelation.Header o entry,
      ScanRelation.PairedPath o h.logical.frozen h.actual next.logical.frozen next.actual ∧ h.logical.cursor < next.logical.cursor := by
  by_cases inside : h.logical.cursor < o.finish
  · obtain ⟨b,prefix_,_,cursor⟩ := ScanAdmission.body o entry h inside
    rcases body_result rows o entry originFrame entryLive b with ⟨f,v,path,finish⟩ | ⟨next,path,larger⟩
    · exact Or.inl ⟨f,v,prefix_.trans path,finish⟩
    · exact Or.inr ⟨next,prefix_.trans path,by simpa only [cursor] using larger⟩
  · exact Or.inl (ScanFinished.natural o entry h inside)

theorem loop_result (rows : ScanRows.Rows) (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (h : ScanRelation.Header o entry) :
    ∃ f v, ScanRelation.PairedPath o h.logical.frozen h.actual f v ∧ ScanFinished.Finished o entry f v := by
  suffices ∀ rank (h : ScanRelation.Header o entry), o.finish-h.logical.cursor = rank →
      ∃ f v, ScanRelation.PairedPath o h.logical.frozen h.actual f v ∧ ScanFinished.Finished o entry f v by
    exact this _ h rfl
  intro rank
  induction rank using Nat.strongRecOn with
  | ind rank ih =>
    intro h rankEq
    rcases header_result rows o entry originFrame entryLive h with finish | ⟨next,path,larger⟩
    · exact finish
    · have bounded := next.logical.sync.cursor_bound
      obtain ⟨f,v,tail_,finish⟩ := ih (o.finish-next.logical.cursor) (by omega) next rfl
      exact ⟨f,v,path.trans tail_,finish⟩

#print axioms body_result
#print axioms loop_result
end SInline.ScanLoop
