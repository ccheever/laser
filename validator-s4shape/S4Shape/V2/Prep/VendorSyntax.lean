import S4Shape.V2.Prep.Syntax
import S4Shape.Callee.Vendor

-- @ref LLP 0002.003#118-s4-the-route — enumerate all three vendor call sites and prove their nonempty continuations.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

def vendorCallAllowed (signature : CallSignature) : Bool :=
  match signature.destinations,signature.name,signature.arguments with
  | ["$callResult199"],"at",[.buffer "b",.value (.local "$callArgument198")] => true
  | ["$callResult251"],"at",[.buffer "b",.value (.local "$callArgument250")] => true
  | ["$callResult219"],"ident_end",[.buffer "b",.value (.local "$callArgument217"),.value (.local "$callArgument218")] => true
  | _,_,_ => false

theorem vendor_call_certificate : stmtCalls vendorCallAllowed LaserFragment.fn_949.body = true := by decide +kernel

theorem vendor_returns_certificate : stmtReturns LaserFragment.fn_949.body = true := by decide +kernel

theorem vendor_call_syntax
    (i : Invocation q LaserFragment.fn_949 LaserFragment.fn_949 VendorPre)
    (paired : Sync (fun _ _ _ => False) [] i c d)
    (pending : c.todo = .stmt (.call dst name args site) :: rest) :
    vendorCallAllowed ⟨dst,name,args,site⟩ = true ∧ ∃ tail, tail ≠ [] ∧ rest = tail ++ i.frozen.todo :=
  sync_call_syntax i paired (vendor_oldActivation i.entries.frozenReady)
    vendor_returns_certificate vendor_call_certificate pending

theorem vendor_call_cases (allowed : vendorCallAllowed ⟨dst,name,args,site⟩ = true) :
    (dst = ["$callResult199"] ∧ name = "at" ∧ args = [.buffer "b",.value (.local "$callArgument198")]) ∨
    (dst = ["$callResult251"] ∧ name = "at" ∧ args = [.buffer "b",.value (.local "$callArgument250")]) ∨
    (dst = ["$callResult219"] ∧ name = "ident_end" ∧ args = [.buffer "b",.value (.local "$callArgument217"),.value (.local "$callArgument218")]) := by
  unfold vendorCallAllowed at allowed
  split at allowed <;> simp_all

#print axioms vendor_call_syntax
end S4Shape.Callee
