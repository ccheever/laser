import S4Shape.V2.ScanJoint.SitesExecuteQuoted

-- @ref LLP 0002.003#118-s4-the-route — the complete identifier route uses the same joint checkpoints and directly executed endpoint calls.
namespace S4Shape.V2.ScanJoint.Identifier
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open ScanProgress (BodyPoint LoadedPoint Header)
structure ExecutionRows : Prop where
  slash : SlashEntry
  vendor : Sites.VendorExecution
  positive : EmitRefines → IdentRefines → Positive
  punctuation : EmitRefines → Punctuation

theorem identifier_loaded_of_execution (vendorRefines : S4Shape.Callee.VendorRefines shapeProgram)
    (rows : ExecutionRows) (emit : EmitRefines) (ident : IdentRefines) : LoadedRoute ScanProgress.Identifier := by
  intro o b r selected
  have entry : Nonempty (EntryPoint o b r) := by
    by_cases slash : b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor) = 47
    · exact rows.slash o b r selected slash
    · exact nonslash_entry o b r selected.1 slash
  obtain ⟨entry⟩ := entry
  obtain ⟨point⟩ := routing_pair_of_execution vendorRefines rows.vendor o b r entry
  have result : TailResult o b r point := by
    by_cases flag : ScanSplit.IdentPunct.identifierFlag
        (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)) point.vendor b.cursor = true
    · exact rows.positive emit ident o b r point flag
    · exact rows.punctuation emit o b r point selected (Bool.eq_false_iff.mpr flag)
  rcases result with ⟨f,v,path,finish⟩ | ⟨h,path,larger⟩
  · exact Or.inl ⟨f,v,point.path.trans path,finish⟩
  · exact Or.inr ⟨h,point.path.trans path,larger⟩

theorem identifier_route_of_execution (vendorRefines : S4Shape.Callee.VendorRefines shapeProgram)
    (rows : ExecutionRows) (emit : EmitRefines) (ident : IdentRefines) : Route ScanProgress.Identifier :=
  route_of_loaded (identifier_loaded_of_execution vendorRefines rows emit ident)


end S4Shape.V2.ScanJoint.Identifier
