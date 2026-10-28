import SInline.ScanSlash
import SInline.ScanPunctBody
import SInline.ScanTokenRows

-- @ref LLP 0002.003#118-s4-the-route — join the checked noncomment slash prefix to ordinary punctuation and the common candidate boundary.
namespace SInline.ScanSlashRoute
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open S4Shape.V2.ScanJoint.Identifier
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

theorem slash (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (b : ScanBody.Point o entry) (r : ScanLoaded.Point o entry b)
    (selected : S4Shape.V2.ScanProgress.Identifier (byteAt o.af b.logical.frozen.state.mem b.logical.cursor)
      (byteAt o.af b.logical.frozen.state.mem (b.logical.cursor+1)))
    (byteEq : byteAt o.af b.logical.frozen.state.mem b.logical.cursor = 47) : ScanTokenRows.Result o entry b r := by
  have same : b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor) = 47 := by
    apply BitVec.eq_of_toNat_eq
    exact byteEq
  obtain ⟨front,p1⟩ := ScanSlash.slash_front o entry originFrame entryLive b r same selected.2.1
  obtain ⟨initial,p2⟩ := ScanEntry.from_front o entry originFrame entryLive b front
  obtain ⟨p,p3⟩ := ScanNondash.route o entry originFrame entryLive b initial (by rw [same]; decide)
  have flag : ScanSplit.IdentPunct.identifierFlag
      (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor)) b.logical.cursor b.logical.cursor = false := by
    rw [same]; simp [ScanSplit.IdentPunct.identifierFlag,letterByte]
  obtain ⟨q⟩ := ScanPunctEntry.enter o entry originFrame entryLive b p selected flag
  have path := p1.trans (p2.trans (p3.trans q.path))
  rcases ScanPunctBody.execute o entry originFrame entryLive b r p q with ⟨f,v,tail,finish⟩ | ⟨c,tail⟩
  · exact Or.inl ⟨f,v,path.trans tail,finish⟩
  · exact Or.inr ⟨c,path.trans tail⟩

#print axioms slash
end SInline.ScanSlashRoute
