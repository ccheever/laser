import S4Shape.V2.ScanJoint.IdentifierRouting
import S4Shape.V2.ScanJoint.Commit

-- @ref LLP 0002.003#118-s4-the-route — leave exact smaller identifier sub-rows while consuming the closed shared prefix and vendor replay.
namespace S4Shape.V2.ScanJoint.Identifier
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open ScanProgress (BodyPoint LoadedPoint Header)

def SlashEntry : Prop :=
  ∀ (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b),
    ScanProgress.Identifier (byteAt o.af b.frozen.state.mem b.cursor)
      (byteAt o.af b.frozen.state.mem (b.cursor+1)) →
    b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor) = 47 → Nonempty (EntryPoint o b r)

def TailResult (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (p : RoutedPoint o b r) : Prop :=
  (∃ f v, PairedPath o p.frozen p.variant f v ∧ Finished o f v) ∨
  ∃ h : Header o, PairedPath o p.frozen p.variant h.frozen h.variant ∧ b.cursor < h.cursor

def Positive : Prop :=
  ∀ (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b) (p : RoutedPoint o b r),
    ScanSplit.IdentPunct.identifierFlag
      (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)) p.vendor b.cursor = true → TailResult o b r p

def Punctuation : Prop :=
  ∀ (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b) (p : RoutedPoint o b r),
    ScanProgress.Identifier (byteAt o.af b.frozen.state.mem b.cursor)
      (byteAt o.af b.frozen.state.mem (b.cursor+1)) →
    ScanSplit.IdentPunct.identifierFlag
      (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)) p.vendor b.cursor = false → TailResult o b r p

structure Rows : Prop where
  slash : SlashEntry
  vendor : VendorCalls
  positive : EmitRefines → IdentRefines → Positive
  punctuation : EmitRefines → Punctuation

theorem identifier_loaded (vendorRefines : S4Shape.Callee.VendorRefines shapeProgram)
    (rows : Rows) (emit : EmitRefines) (ident : IdentRefines) : LoadedRoute ScanProgress.Identifier := by
  intro o b r selected
  have entry : Nonempty (EntryPoint o b r) := by
    by_cases slash : b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor) = 47
    · exact rows.slash o b r selected slash
    · exact nonslash_entry o b r selected.1 slash
  obtain ⟨entry⟩ := entry
  obtain ⟨point⟩ := routing_pair vendorRefines rows.vendor o b r entry
  have result : TailResult o b r point := by
    by_cases flag : ScanSplit.IdentPunct.identifierFlag
        (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)) point.vendor b.cursor = true
    · exact rows.positive emit ident o b r point flag
    · exact rows.punctuation emit o b r point selected (Bool.eq_false_iff.mpr flag)
  rcases result with ⟨f,v,path,finish⟩ | ⟨h,path,larger⟩
  · exact Or.inl ⟨f,v,point.path.trans path,finish⟩
  · exact Or.inr ⟨h,point.path.trans path,larger⟩

theorem identifier_route (vendorRefines : S4Shape.Callee.VendorRefines shapeProgram)
    (rows : Rows) (emit : EmitRefines) (ident : IdentRefines) : Route ScanProgress.Identifier :=
  route_of_loaded (identifier_loaded vendorRefines rows emit ident)

#print axioms identifier_loaded
#print axioms identifier_route
end S4Shape.V2.ScanJoint.Identifier
