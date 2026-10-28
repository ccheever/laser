import SInline.ScanVendorPositive
import SInline.ScanPunctBody
import SInline.ScanTokenRows

-- @ref LLP 0002.003#118-s4-the-route — exhaust dash/vendor endpoints: a longer vendor token reaches the common identifier assignment; an unchanged endpoint reuses punctuation.
namespace SInline.ScanDash
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open S4Shape.V2 ScanJoint.Identifier
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
 theorem route (o : ScanProgress.Origin) (entry : Config) (originFrame : o.variant = Projection.config shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (b : ScanBody.Point o entry) (r : ScanLoaded.Point o entry b)
    (selected : ScanProgress.Identifier (byteAt o.af b.logical.frozen.state.mem b.logical.cursor)
      (byteAt o.af b.logical.frozen.state.mem (b.logical.cursor+1)))
    (byteEq : byteAt o.af b.logical.frozen.state.mem b.logical.cursor = 45) : ScanTokenRows.Result o entry b r := by
  have dash : b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor) = 45 := BitVec.eq_of_toNat_eq byteEq
  obtain ⟨initial,prefix_⟩ := ScanEntry.nonslash o entry originFrame entryLive b r selected.1 (by rw [dash]; decide)
  obtain ⟨p,path⟩ := ScanVendorRouting.route o entry originFrame entryLive b initial dash
  by_cases advance : b.logical.cursor < p.value
  · have flag : ScanSplit.IdentPunct.identifierFlag
        (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor)) p.value b.logical.cursor = true := by
      simp [ScanSplit.IdentPunct.identifierFlag,advance]
    obtain ⟨c,tail⟩ := ScanVendorPositive.candidate o entry originFrame entryLive b r p flag advance
    exact Or.inr ⟨c,prefix_.trans (path.trans tail)⟩
  · have equal : p.value = b.logical.cursor := by have := p.lower; omega
    let np : ScanNondash.Point o entry b := ⟨p.frozen,p.actual,p.sync,p.live,p.effect,p.frozenReads,p.actualReads,
      by simpa only [equal] using p.frozenVendor,by simpa only [equal] using p.actualVendor,
      by simpa only [equal] using p.frozenTodo,by simpa only [equal] using p.actualTodo⟩
    have flag : ScanSplit.IdentPunct.identifierFlag
        (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor)) b.logical.cursor b.logical.cursor = false := by
      rw [dash]; simp [ScanSplit.IdentPunct.identifierFlag,letterByte]
    obtain ⟨q⟩ := ScanPunctEntry.enter o entry originFrame entryLive b np selected flag
    rcases ScanPunctBody.execute o entry originFrame entryLive b r np q with ⟨f,v,tail,finish⟩ | ⟨c,tail⟩
    · exact Or.inl ⟨f,v,prefix_.trans (path.trans (q.path.trans tail)),finish⟩
    · exact Or.inr ⟨c,prefix_.trans (path.trans (q.path.trans tail))⟩
#print axioms route
end SInline.ScanDash
