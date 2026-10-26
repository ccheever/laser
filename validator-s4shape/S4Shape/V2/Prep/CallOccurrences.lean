import S4Shape.V2.Prep.SourceSyntax

-- @ref LLP 0002.003#118-s4-the-route — retain each exact frozen call occurrence, including its source site and argument temporaries, across real source execution.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384

 def callOccurrences : Stmt → List Stmt
  | .seq a b => callOccurrences a ++ callOccurrences b
  | .ite prep _ yes no => callOccurrences prep ++ callOccurrences yes ++ callOccurrences no
  | .while prep _ _ body => callOccurrences prep ++ callOccurrences body
  | .call dst name args site => [.call dst name args site]
  | _ => []

 def signatureOccurs (body : Stmt) (signature : CallSignature) : Bool :=
  (callOccurrences body).any fun stmt => decide (stmt = .call signature.destinations signature.name signature.arguments signature.site)

 theorem root_occurrences_certificate : flowCalls (signatureOccurs LaserFragment.fn_935.body) LaserFragment.fn_935.body = true := by decide +kernel
 theorem scan_occurrences_certificate : flowCalls (signatureOccurs LaserFragment.fn_934.body) LaserFragment.fn_934.body = true := by decide +kernel

 theorem signatureOccurs_mem (accepted : signatureOccurs body ⟨dst,name,args,site⟩ = true) :
    .call dst name args site ∈ callOccurrences body := by
  obtain ⟨stmt,member,equal⟩ := List.any_eq_true.mp accepted
  have equal : stmt = .call dst name args site := of_decide_eq_true equal
  exact equal ▸ member

 theorem root_source_occurrence (pre : RootPre a entry)
    (reached : Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} c)
    (same : c.frame = entry.frame) (pending : c.todo = .stmt (.call dst name args site) :: rest) :
    .call dst name args site ∈ callOccurrences LaserFragment.fn_935.body := by
  have ready := root_pre_ready pre
  exact signatureOccurs_mem (source_flow_call_syntax ready (root_oldActivation ready) root_returns_certificate
    root_occurrences_certificate root_scoped_certificate reached same pending).1

 theorem scan_source_occurrence (pre : ScanPre a entry)
    (reached : Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_934.body :: entry.todo} c)
    (same : c.frame = entry.frame) (pending : c.todo = .stmt (.call dst name args site) :: rest) :
    .call dst name args site ∈ callOccurrences LaserFragment.fn_934.body := by
  obtain ⟨s,start,finish,available,entryReady,ready,inputs⟩ := pre
  exact signatureOccurs_mem (source_flow_call_syntax entryReady.2 (scan_oldActivation entryReady.2) scan_returns_certificate
    scan_occurrences_certificate scan_scoped_certificate reached same pending).1

 def rootEmitOccurrences : List Stmt := (callOccurrences LaserFragment.fn_935.body).filter fun stmt =>
   match stmt with | .call _ "emit" _ _ => true | _ => false

 theorem root_emit_source_occurrence (pre : RootPre a entry)
    (reached : Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} c)
    (same : c.frame = entry.frame) (pending : c.todo = .stmt (.call dst "emit" args site) :: rest) :
    .call dst "emit" args site ∈ rootEmitOccurrences := by
  exact List.mem_filter.mpr ⟨root_source_occurrence pre reached same pending,rfl⟩

#print axioms root_emit_source_occurrence
end S4Shape.Callee
