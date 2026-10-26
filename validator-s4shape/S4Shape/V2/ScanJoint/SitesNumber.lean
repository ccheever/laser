import S4Shape.V2.Prep.ScanThresholdEntry
import S4Shape.V2.Prep.SourcePrepared
import S4Shape.V2.ScanJoint.SitesVendor
import S4Shape.V2.ScanJoint.NumberRefinement

-- @ref LLP 0002.003#118-s4-the-route — close both nested number threshold call sites for any shared-interface program, including V2 and V2-lite.
namespace S4Shape.Callee.ScanNumberSites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.Symbolic Simple Scanners
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
variable {c : Config}

 def shape (signature : CallSignature) : Bool :=
  match signature with
  | ⟨[_],"threshold_digit",[.value (.local _)],_⟩ => true
  | _ => false
 theorem shape_certificate : flowCalls shape LaserFragment.fn_938.body = true := by decide +kernel
 theorem policy_certificate : flowCalls (callPolicyAllowed LaserFragment.fn_938 [] ["threshold_digit"])
    LaserFragment.fn_938.body = true := by decide +kernel
 theorem returns_certificate : stmtReturns LaserFragment.fn_938.body = true := by decide +kernel
 theorem scope_certificate : prepStmtScoped 0 LaserFragment.fn_938.body = true := by decide +kernel

 theorem shape_arguments (accepted : shape ⟨dst,name,args,site⟩ = true)
    (pending : c.todo = .stmt (.call dst name args site) :: rest) :
    ∃ arg destination, c.todo = .stmt (.call [destination] "threshold_digit" [.value (.local arg)] site) :: rest := by
  unfold shape at accepted
  cases dst with
  | nil => cases accepted
  | cons destination remaining =>
    cases remaining <;> try {cases accepted}
    split at accepted <;> try {cases accepted}
    rename_i arg eq
    cases eq
    exact ⟨_,destination,pending⟩

 theorem prepared_rows (interface : SameInterface q)
    (lookup : q.function "threshold_digit" = .ok LaserFragment.fn_937) :
    PreparedSiteRows q LaserFragment.fn_938 NumberPre (fun _ _ _ => False) []
      Unit LiteWire.numberCallees (fun _ => True) := by
  intro i c d paired call
  obtain ⟨dst,name,args,site,rest,pending⟩ := call
  have old := Round3.number_oldActivation i.entries.frozenReady
  have syntax_ := sync_flow_call_syntax i paired old returns_certificate shape_certificate scope_certificate pending
  obtain ⟨arg,destination,pending'⟩ := shape_arguments syntax_.1 pending
  have policy := sync_flow_call_syntax i paired old returns_certificate policy_certificate scope_certificate pending'
  obtain ⟨tail,nonempty,restEq⟩ := policy.2
  have declared := single_destination_decl_of_policy policy.1 (show lexerS3.function "threshold_digit" = .ok LaserFragment.fn_937 from rfl)
    (show LaserFragment.fn_937.results = [.int .w8 .unsigned .machine] from rfl)
  obtain ⟨bd,binding,type⟩ := Hoare.binding_of_decl (sync_live_frames i paired).1.shape declared
  obtain ⟨count,reached⟩ := paired.reached
  obtain ⟨run⟩ := number_frozen i.af i.frozen i.pre
  obtain ⟨entered,prepared⟩ := call_prepared_of_source i.entries.frozenReady old run reached paired.frozenEffect.1 pending'
  obtain ⟨index,read⟩ := threshold_argument_of_prepared prepared
  obtain ⟨begin,finish,entry,source,pool,slice,inputs⟩ := i.pre
  have sameMem : c.state.mem = i.frozen.state.mem := by
    funext addr
    exact (paired.frozenEffect.2.2.2.2.1 addr (by simp)).1
  have sameInit : c.state.initialized = i.frozen.state.initialized := by
    funext addr
    exact (paired.frozenEffect.2.2.2.2.1 addr (by simp)).2
  have currentPool : Pool i.af c := pool_of_same_bytes pool paired.frozenEffect.1 sameMem sameInit
  refine ⟨(),trivial,?_⟩
  apply scalar_site_data i paired LiteWire.thresholdRow (by rfl) lookup (by rfl) (by rfl) (by rfl)
    (by intro _ _ _; exact id) pending' tail nonempty restEq
  · exact destinations_private_of_policy policy.1
  · exact threshold_prepared_pair_of_sync interface lookup i paired currentPool (by decide)
      (fun _ impossible => impossible.elim) arg destination index bd read binding (congrArg Local.ty type) pending'

 theorem call_sites (interface : SameInterface q)
    (lookup : q.function "threshold_digit" = .ok LaserFragment.fn_937) :
    CallSites q numberRow (Callee.Sync (fun _ _ _ => False) []) Unit LiteWire.numberCallees (fun _ => True) :=
  call_sites_of_family_of_prep_rows q _ _ _ _
    (fun i => Round3.number_oldActivation i.entries.frozenReady) _ _ _ (prepared_rows interface lookup)

#print axioms prepared_rows
#print axioms call_sites
end S4Shape.Callee.ScanNumberSites

namespace S4Shape.V2.ScanJoint.Sites
 theorem number_call_sites : Decimal.NumberCallSites :=
   Callee.ScanNumberSites.call_sites interface (by rfl)
 theorem lite_number_call_sites :
    Callee.CallSites Callee.Lite.program Callee.numberRow (Callee.Sync (fun _ _ _ => False) [])
      Unit Callee.LiteWire.numberCallees (fun _ => True) :=
   Callee.ScanNumberSites.call_sites Callee.Lite.interface (by rfl)
#print axioms number_call_sites
#print axioms lite_number_call_sites
end S4Shape.V2.ScanJoint.Sites
