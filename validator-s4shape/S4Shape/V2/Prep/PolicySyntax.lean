import S4Shape.V2.Prep.FlowSyntax
import S4Shape.Callee.Lite

-- @ref LLP 0002.003#118-s4-the-route — finite call-name, result-type, destination-policy and continuation certificates for scan and root.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

def destinationsPrivate (caller : Function) (mutable : List Name) (signature : CallSignature) : Bool :=
  (caller.params.flatMap paramNames).all fun name => mutable.contains name || !signature.destinations.contains name

def destinationsTyped (caller : Function) (signature : CallSignature) : Bool :=
  match lexerS3.function signature.name with
  | .error _ => false
  | .ok callee => decide (signature.destinations.length = callee.results.length) &&
      (signature.destinations.zip callee.results).all fun (name,ty) =>
        decide (caller.locals.find? (·.name == name) = some ⟨name,ty,name⟩)

def callPolicyAllowed (caller : Function) (mutable names : List Name) (signature : CallSignature) : Bool :=
  names.contains signature.name && destinationsPrivate caller mutable signature && destinationsTyped caller signature

def rootCallNames : List Name := ["trimmed_end","at","declaration","scan_line","emit"]
def scanCallNames : List Name := ["at","vendor_end","ident_end","number_overflows","template_end","punct","emit"]

theorem root_call_policy_certificate :
    flowCalls (callPolicyAllowed LaserFragment.fn_935 [] rootCallNames) LaserFragment.fn_935.body = true := by decide +kernel

theorem scan_call_policy_certificate :
    flowCalls (callPolicyAllowed LaserFragment.fn_934 scanMutable scanCallNames) LaserFragment.fn_934.body = true := by decide +kernel

theorem root_returns_certificate : stmtReturns LaserFragment.fn_935.body = true := by decide +kernel
theorem scan_returns_certificate : stmtReturns LaserFragment.fn_934.body = true := by decide +kernel
theorem root_scoped_certificate : prepStmtScoped 0 LaserFragment.fn_935.body = true := by decide +kernel
theorem scan_scoped_certificate : prepStmtScoped 0 LaserFragment.fn_934.body = true := by decide +kernel

theorem destinations_private_of_policy (allowed : callPolicyAllowed caller mutable names signature = true) :
    ∀ formal ∈ caller.params.flatMap paramNames, formal ∉ mutable → formal ∉ signature.destinations := by
  have accepted : destinationsPrivate caller mutable signature = true :=
    (show names.contains signature.name = true ∧ destinationsPrivate caller mutable signature = true ∧ destinationsTyped caller signature = true by
      simpa only [callPolicyAllowed,Bool.and_eq_true,and_assoc] using allowed).2.1
  intro formal member readonly
  have both := List.all_eq_true.mp accepted formal member
  simpa [List.contains_eq_mem,readonly] using both

theorem single_destination_decl_of_policy
    (allowed : callPolicyAllowed caller mutable names ⟨[dst],name,args,site⟩ = true)
    (lookup : lexerS3.function name = .ok fn) (results : fn.results = [ty]) :
    caller.locals.find? (·.name == dst) = some ⟨dst,ty,dst⟩ := by
  have typed : destinationsTyped caller ⟨[dst],name,args,site⟩ = true :=
    (show names.contains name = true ∧ destinationsPrivate caller mutable ⟨[dst],name,args,site⟩ = true ∧
      destinationsTyped caller ⟨[dst],name,args,site⟩ = true by simpa only [callPolicyAllowed,Bool.and_eq_true,and_assoc] using allowed).2.2
  simpa [destinationsTyped,lookup,results,List.all_cons] using typed

theorem pair_destination_decl_of_policy
    (allowed : callPolicyAllowed caller mutable names ⟨[dst0,dst1],name,args,site⟩ = true)
    (lookup : lexerS3.function name = .ok fn) (results : fn.results = [ty0,ty1]) :
    caller.locals.find? (·.name == dst0) = some ⟨dst0,ty0,dst0⟩ ∧
    caller.locals.find? (·.name == dst1) = some ⟨dst1,ty1,dst1⟩ := by
  have typed : destinationsTyped caller ⟨[dst0,dst1],name,args,site⟩ = true :=
    (show names.contains name = true ∧ destinationsPrivate caller mutable ⟨[dst0,dst1],name,args,site⟩ = true ∧
      destinationsTyped caller ⟨[dst0,dst1],name,args,site⟩ = true by
        simpa only [callPolicyAllowed,Bool.and_eq_true,and_assoc] using allowed).2.2
  simpa [destinationsTyped,lookup,results,List.all_cons] using typed

theorem root_call_policy_syntax
    (i : Invocation q LaserFragment.fn_935 LaserFragment.fn_935 RootPre)
    (paired : Sync (fun a _ => rootWrites a) [] i c d)
    (pending : c.todo = .stmt (.call dst name args site) :: rest) :
    callPolicyAllowed LaserFragment.fn_935 [] rootCallNames ⟨dst,name,args,site⟩ = true ∧
      ∃ tail, tail ≠ [] ∧ rest = tail ++ i.frozen.todo :=
  sync_flow_call_syntax i paired (root_oldActivation i.entries.frozenReady) root_returns_certificate
    root_call_policy_certificate root_scoped_certificate pending

theorem scan_call_policy_syntax
    (i : Invocation q LaserFragment.fn_934 LaserFragment.fn_934 ScanPre)
    (paired : Sync scanWritesFor scanMutable i c d)
    (pending : c.todo = .stmt (.call dst name args site) :: rest) :
    callPolicyAllowed LaserFragment.fn_934 scanMutable scanCallNames ⟨dst,name,args,site⟩ = true ∧
      ∃ tail, tail ≠ [] ∧ rest = tail ++ i.frozen.todo :=
  sync_flow_call_syntax i paired (scan_oldActivation i.entries.frozenReady) scan_returns_certificate
    scan_call_policy_certificate scan_scoped_certificate pending

#print axioms root_call_policy_syntax
#print axioms scan_call_policy_syntax
end S4Shape.Callee
