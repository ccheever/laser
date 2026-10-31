import SDscan.Split.HelperIdent.Completion
import SDscan.Split.HelperIdent.Gate

/-! [inferred] Closed transfer of the frozen separately callable identifier
helper substitution, using the exact NEON words and one actual execution.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — prove the frozen HelperIdentRow without target execution premises.
-/
namespace SDscan.Split.HelperIdent

theorem proof : SDscan.Split.HelperIdentRow := proof_of_gate Contextual.gate_transfer

#print axioms proof
end SDscan.Split.HelperIdent
