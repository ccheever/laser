import S4Shape.V2.Prep.SourcePrepared
import S4Shape.V2.Prep.ResourceRows

-- @ref LLP 0002.003#118-s4-the-route — discharge source-only lookahead/punctuation resource rows without any target configuration or resource hypothesis.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384

 theorem root_at_source_row : SourceSiteRow LaserFragment.fn_935 RootPre "at"
    (fun _ entry c => AtInputSiteFacts LaserFragment.fn_935 [] entry c) := by
  intro a entry c count pre reached same callers dst args site rest pending
  have ready := root_pre_ready pre
  have shape := (source_flow_call_syntax ready (root_oldActivation ready) root_returns_certificate
    root_call_shape_certificate root_scoped_certificate reached same pending).1
  obtain ⟨arg,destination,site',rest',pending'⟩ := root_at_arguments shape pending
  obtain ⟨entered,prepared⟩ := root_call_prepared_of_source pre reached same pending'
  obtain ⟨index,read⟩ := at_argument_of_prepared prepared
  exact atInputSiteFacts_of_arguments (root_source_policy pre reached same)
    ⟨arg,destination,index,site',rest',pending',read⟩

 theorem scan_at_source_row : SourceSiteRow LaserFragment.fn_934 ScanPre "at"
    (fun _ entry c => AtSiteFacts LaserFragment.fn_934 scanMutable entry c) := by
  intro a entry c count pre reached same callers dst args site rest pending
  obtain ⟨s,start,finish,available,entryReady,ready,inputs⟩ := pre
  have shape := (source_flow_call_syntax entryReady.2 (scan_oldActivation entryReady.2) scan_returns_certificate
    scan_call_shape_certificate scan_scoped_certificate reached same pending).1
  have pre : ScanPre a entry := ⟨s,start,finish,available,entryReady,ready,inputs⟩
  exact atSiteFacts_of_arguments (scan_source_policy pre reached same) (scan_at_arguments shape pending)

 theorem scan_punct_source_row : SourceSiteRow LaserFragment.fn_934 ScanPre "punct"
    (fun _ entry c => PunctSiteFacts LaserFragment.fn_934 scanMutable entry c) := by
  intro a entry c count pre reached same callers dst args site rest pending
  obtain ⟨s,start,finish,available,entryReady,ready,inputs⟩ := pre
  have shape := (source_flow_call_syntax entryReady.2 (scan_oldActivation entryReady.2) scan_returns_certificate
    scan_call_shape_certificate scan_scoped_certificate reached same pending).1
  have pre : ScanPre a entry := ⟨s,start,finish,available,entryReady,ready,inputs⟩
  exact punctSiteFacts_of_arguments (scan_source_policy pre reached same) (scan_punct_arguments shape pending)

 theorem root_source_calls_of_resources (resources : RootSourceResources) : RootSourceCalls := by
  intro a entry c count pre reached same callers call
  obtain ⟨dst,name,args,site,rest,pending⟩ := call
  have names := callPolicy_name (root_source_policy pre reached same _ _ _ _ _ pending).1
  simp only [rootCallNames,List.mem_cons,List.not_mem_nil,or_false] at names
  rcases names with rfl | rfl | rfl | rfl | rfl
  · exact ⟨.trimmed,resources.trimmed a entry c count pre reached same callers _ _ _ _ pending⟩
  · exact ⟨.at,root_at_source_row a entry c count pre reached same callers _ _ _ _ pending⟩
  · exact ⟨.declaration,resources.declaration a entry c count pre reached same callers _ _ _ _ pending⟩
  · exact ⟨.scan,resources.scan a entry c count pre reached same callers _ _ _ _ pending⟩
  · exact ⟨.emit,resources.emit a entry c count pre reached same callers _ _ _ _ pending⟩

 theorem scan_source_calls_of_resources (resources : ScanSourceResources) : ScanSourceCalls := by
  intro a entry c count pre reached same callers call
  obtain ⟨dst,name,args,site,rest,pending⟩ := call
  have names := callPolicy_name (scan_source_policy pre reached same _ _ _ _ _ pending).1
  simp only [scanCallNames,List.mem_cons,List.not_mem_nil,or_false] at names
  rcases names with rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact ⟨.at,scan_at_source_row a entry c count pre reached same callers _ _ _ _ pending⟩
  · exact ⟨.vendor,resources.vendor a entry c count pre reached same callers _ _ _ _ pending⟩
  · exact ⟨.ident,resources.ident a entry c count pre reached same callers _ _ _ _ pending⟩
  · exact ⟨.number,resources.number a entry c count pre reached same callers _ _ _ _ pending⟩
  · exact ⟨.template,resources.template a entry c count pre reached same callers _ _ _ _ pending⟩
  · exact ⟨.punct,scan_punct_source_row a entry c count pre reached same callers _ _ _ _ pending⟩
  · exact ⟨.emit,resources.emit a entry c count pre reached same callers _ _ _ _ pending⟩

#print axioms root_at_source_row
#print axioms scan_at_source_row
#print axioms scan_punct_source_row
end S4Shape.Callee
