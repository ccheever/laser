import SPromote.CopyRegisters
import SPromote.CallSites

/-!
[inferred] The fixed reload sequences avoid both reserved scalar registers.
This is checked independently of ordinary data liveness and LR-origin framing.
-- @ref LLP 0002.003#118-s4-the-route — preserve x18 and x29 through suspended-frame reloads.
-/
namespace SPromote.ReloadReserved
open Validator Showcase.FragmentV1 Lower.FragmentV1 CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def siteCheck (index : Nat) : Bool := (Transfers.reloads index).all (fun operation =>
  decide (CopyRegisters.Avoids 18 operation) && decide (CopyRegisters.Avoids 29 operation))

theorem all_sites : Target.calls.all (fun site => siteCheck site.index) = true := by decide +kernel

theorem checked (index : Nat) : siteCheck index = true := by
  apply CallSites.all_indices (fun index => siteCheck index = true) _ _ index
  · intro index empty
    simp only [siteCheck,Transfers.reloads,empty,List.map_nil,List.all_nil]
  · intro site member
    exact List.all_eq_true.mp all_sites site member

theorem avoids (index : Nat) (operation : Copy 3238) (member : operation ∈ Transfers.reloads index) :
    CopyRegisters.Avoids 18 operation ∧ CopyRegisters.Avoids 29 operation := by
  have check := List.all_eq_true.mp (checked index) operation member
  simpa only [Bool.and_eq_true,decide_eq_true_eq] using check

#print axioms avoids
end SPromote.ReloadReserved
