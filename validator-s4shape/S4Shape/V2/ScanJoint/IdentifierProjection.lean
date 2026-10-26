import S4Shape.V2.ScanJoint.IdentifierClosed

-- @ref LLP 0002.003#118-s4-the-route — the representative identifier proof discharges all three route interfaces from one joint witness.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer

theorem identifier_three_routes (vendor : S4Shape.Callee.VendorRefines shapeProgram)
    (calls : PreparedCalls) (emit : EmitRefines) (ident : IdentRefines) :
    ScanProgress.Route ScanProgress.Identifier ∧
      ScanValues.Replay.Route ScanProgress.Identifier ∧ ScanMemory.RouteReplay.Route ScanProgress.Identifier := by
  have joint := identifier vendor calls emit ident
  exact ⟨joint.progress,joint.values,joint.memory⟩

#print axioms identifier_three_routes
end S4Shape.V2.ScanJoint
