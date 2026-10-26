import S4Shape.V2.ScanJoint.QuotedEntry

-- @ref LLP 0002.003#115-for-ccheever — expose exact quoted arm obligations after their closed common entry.
namespace S4Shape.V2.ScanJoint.Quoted
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open ScanProgress (BodyPoint LoadedPoint Header)

def ArmReplay (flavor : Flavor) : Prop :=
  ∀ (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (q : Point o b r flavor (arm false flavor) (arm true flavor)),
    (∃ f v, PairedPath o q.frozen q.variant f v ∧ Finished o f v) ∨
      ∃ h : Header o, PairedPath o q.frozen q.variant h.frozen h.variant ∧ b.cursor < h.cursor

structure Rows : Prop where
  stringLiteral : ArmReplay .stringLiteral
  template : ArmReplay .template
  color : ArmReplay .color

theorem quoted_loaded (rows : Rows) : LoadedRoute ScanProgress.Quoted := by
  intro o b r selected
  have flavor : ∃ flavor : Flavor, byteAt o.af b.frozen.state.mem b.cursor = flavor.byte := by
    rcases selected.2.2 with string_ | template_ | color
    · exact ⟨.stringLiteral,string_⟩
    · exact ⟨.template,template_⟩
    · exact ⟨.color,color⟩
  obtain ⟨flavor,byte⟩ := flavor
  obtain ⟨q⟩ := quoted_entry o b r flavor selected.1 byte
  have result : ArmReplay flavor := by
    cases flavor
    · exact rows.stringLiteral
    · exact rows.template
    · exact rows.color
  rcases result o b r q with ⟨f,v,path,finish⟩ | ⟨h,path,larger⟩
  · exact Or.inl ⟨f,v,q.path.trans path,finish⟩
  · exact Or.inr ⟨h,q.path.trans path,larger⟩

theorem quoted (rows : Rows) : Route ScanProgress.Quoted := route_of_loaded (quoted_loaded rows)

#print axioms quoted
end S4Shape.V2.ScanJoint.Quoted
