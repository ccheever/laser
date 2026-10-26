import S4Shape.V2.Prep.PolicySyntax
import S4Shape.V2.Prep.AugmentSites

-- @ref LLP 0002.003#118-s4-the-route — certify all actual frozen call argument modes independently of runtime resource admission.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384

 def rootCallShape (sig : CallSignature) : Bool :=
  match sig.destinations,sig.name,sig.arguments with
  | [_],"at",[.buffer "b",.value (.local _)] => true
  | [_],"trimmed_end",[.buffer "b",.value (.local _),.value (.local _)] => true
  | [_],"declaration",[.buffer "b",.value (.local _),.value (.local _)] => true
  | ["$callResult267"],"scan_line",[.buffer "b",.value (.local "$callArgument265"),.value (.local "$callArgument266"),
      .inout ["s@5117.ntok","s@5117.nref","s@5117.depth","s@5117.line","s@5117.base","s@5117.seen","s@5117.first","s@5117.second"],.buffer "toks",.inout ["bad_col@6782"]] => true
  | [],"emit",[.buffer "toks",.value (.local _),.value (.local _),.value (.local _),.value (.local _),.inout ["s@5117.ntok","s@5117.nref","s@5117.depth","s@5117.line","s@5117.base","s@5117.seen","s@5117.first","s@5117.second"]] => true
  | _,_,_ => false

 def scanCallShape (sig : CallSignature) : Bool :=
  match sig.destinations,sig.name,sig.arguments with
  | [_],"at",[.buffer "b",.value (.local _)] => true
  | [_],"vendor_end",[.buffer "b",.value (.local _),.value (.local _)] => true
  | [_],"ident_end",[.buffer "b",.value (.local _),.value (.local _)] => true
  | [_],"number_overflows",[.buffer "b",.value (.local _),.value (.local _)] => true
  | [_,_],"template_end",[.buffer "b",.value (.local _),.value (.local _),.value (.local _),.buffer "toks"] => true
  | [_],"punct",[.value (.local _),.value (.local _)] => true
  | [],"emit",[.buffer "toks",.value (.local _),.value (.local _),.value (.local _),.value (.local _),.inout ["s@1319.ntok","s@1319.nref","s@1319.depth","s@1319.line","s@1319.base","s@1319.seen","s@1319.first","s@1319.second"]] => true
  | _,_,_ => false

 theorem root_call_shape_certificate : flowCalls rootCallShape LaserFragment.fn_935.body = true := by decide +kernel
 theorem scan_call_shape_certificate : flowCalls scanCallShape LaserFragment.fn_934.body = true := by decide +kernel

 theorem root_call_shape
    (i : Invocation q LaserFragment.fn_935 LaserFragment.fn_935 RootPre)
    (paired : Sync (fun a _ => rootWrites a) [] i c d)
    (pending : c.todo = .stmt (.call dst name args site) :: rest) : rootCallShape ⟨dst,name,args,site⟩ = true :=
  (sync_flow_call_syntax i paired (root_oldActivation i.entries.frozenReady) root_returns_certificate
    root_call_shape_certificate root_scoped_certificate pending).1

 theorem scan_call_shape
    (i : Invocation q LaserFragment.fn_934 LaserFragment.fn_934 ScanPre)
    (paired : Sync scanWritesFor scanMutable i c d)
    (pending : c.todo = .stmt (.call dst name args site) :: rest) : scanCallShape ⟨dst,name,args,site⟩ = true :=
  (sync_flow_call_syntax i paired (scan_oldActivation i.entries.frozenReady) scan_returns_certificate
    scan_call_shape_certificate scan_scoped_certificate pending).1

 theorem root_at_arguments (shape : rootCallShape ⟨dst,"at",args,site⟩ = true)
    (pending : c.todo = .stmt (.call dst "at" args site) :: rest) : AtArguments c := by
  unfold rootCallShape at shape
  split at shape <;> simp_all [AtArguments]

 theorem scan_at_arguments (shape : scanCallShape ⟨dst,"at",args,site⟩ = true)
    (pending : c.todo = .stmt (.call dst "at" args site) :: rest) : AtArguments c := by
  unfold scanCallShape at shape
  split at shape <;> simp_all [AtArguments]

 theorem scan_punct_arguments (shape : scanCallShape ⟨dst,"punct",args,site⟩ = true)
    (pending : c.todo = .stmt (.call dst "punct" args site) :: rest) : PunctArguments c := by
  unfold scanCallShape at shape
  split at shape <;> simp_all [PunctArguments]

end S4Shape.Callee
