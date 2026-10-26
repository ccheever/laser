import S4Shape.V2.Prep.ScanFrameEntry
import S4Shape.V2.Prep.ResourceRows
import S4Shape.V2.ScanJoint.SitesVendor
import S4Shape.V2.ScanJoint.TemplateRefinement

-- @ref LLP 0002.003#118-s4-the-route — close nested template lookaheads and reduce scratch-frame calls to their frozen scalar slot admission, with all pairing and resumption constructed.
namespace S4Shape.Callee.ScanTemplateSites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

 theorem footprint_eq (pre : TemplatePre a entry) :
    ∃ start limit scratch, templateWrites a entry = TokenRange a scratch (limit-start) ∧
      scratch+(limit-start) ≤ a.tokenCapacity := by
  obtain ⟨start,limit,committed,scratch,slots,ready,source,tokens,lower,upper,padding,storage,room,prefix_,inputs⟩ := pre
  have maxInput : a.n ≤ 16777214 := source.1.1.1
  have value (name : Name) (n : Nat) (bound : n < 2^64) (read : entry.frame.read entry.state name = .ok (u64 n)) :
      localNat entry name = n := by
    simp only [localNat,read,u64]
    exact Nat.mod_eq_of_lt bound
  have startV := value "start@1450" start (by omega) (inputs ("start@1450",u64 start) (by simp))
  have limitV := value "limit@1463" limit (by omega) (inputs ("limit@1463",u64 limit) (by simp))
  have scratchV := value "scratch@1476" scratch (by have := storage.2.1; have := storage.2.2; omega) (inputs ("scratch@1476",u64 scratch) (by simp))
  exact ⟨start,limit,scratch,by simp only [templateWrites,startV,limitV,scratchV],by have := storage.2.1; omega⟩

 theorem footprint (pre : TemplatePre a entry) : WritableFootprint p a (templateWrites a entry) := by
  obtain ⟨start,limit,scratch,eq,bound⟩ := footprint_eq pre
  rw [eq]
  exact token_writable_footprint bound

 theorem variant_footprint (i : Invocation q LaserFragment.fn_947 LaserFragment.fn_947 TemplatePre) :
    WritableFootprint q i.av (templateWrites i.af i.frozen) := by
  obtain ⟨start,limit,scratch,eq,bound⟩ := footprint_eq i.pre
  rw [eq]
  have same : TokenRange i.af scratch (limit-start) = TokenRange i.av scratch (limit-start) := by
    simp only [TokenRange,ByteRange,i.same.2.1]
  rw [same]
  exact token_writable_footprint (by rw [←i.same.2.2.2.2.2.1]; exact bound)

 theorem resources (i : Invocation q LaserFragment.fn_947 LaserFragment.fn_947 TemplatePre)
    (paired : Sync templateWrites [] i c d) : Source i.af c ∧ Tokens i.af c := by
  obtain ⟨_,_,_,_,_,_,source,tokens,_⟩ := i.pre
  exact ⟨source_of_effect source (footprint i.pre) paired.frozenEffect,
    tokens_of_effect tokens (footprint i.pre) paired.frozenEffect⟩

 def shape (signature : CallSignature) : Bool :=
  match signature with
  | ⟨[_],"at",[.buffer "b",.value (.local _)],_⟩ => true
  | ⟨[],"frame",[.buffer "toks",.value (.local _),.value (.local _)],_⟩ => true
  | _ => false
 theorem shape_certificate : flowCalls shape LaserFragment.fn_947.body = true := by decide +kernel
 theorem policy_certificate : flowCalls (callPolicyAllowed LaserFragment.fn_947 [] ["at","frame"])
    LaserFragment.fn_947.body = true := by decide +kernel
 theorem returns_certificate : stmtReturns LaserFragment.fn_947.body = true := by decide +kernel
 theorem scope_certificate : prepStmtScoped 0 LaserFragment.fn_947.body = true := by decide +kernel

 theorem at_site (interface : SameInterface q) (lookup : q.function "at" = .ok LaserFragment.fn_944)
    (i : Invocation q LaserFragment.fn_947 LaserFragment.fn_947 TemplatePre)
    (paired : Sync templateWrites [] i c d)
    (pending : c.todo = .stmt (.call dst "at" args site) :: rest) :
    PreparedSiteData i atRow templateWrites [] c d := by
  have old := Round3.template_oldActivation i.entries.frozenReady
  have shaped := (sync_flow_call_syntax i paired old returns_certificate shape_certificate scope_certificate pending).1
  have arguments : AtArguments c := by
    unfold shape at shaped
    split at shaped <;> simp_all [AtArguments]
  have policy : SourceCallPolicy LaserFragment.fn_947 [] ["at","frame"] i.frozen c := by
    intro dst name args site rest pending
    exact sync_flow_call_syntax i paired old returns_certificate policy_certificate scope_certificate pending
  have facts := atSiteFacts_of_arguments policy arguments
  exact at_site_data_of_syntax interface lookup i paired old template_frozen
    (resources i paired).1 (by decide) (by decide) (variant_footprint i) facts

 structure FrameFacts (a : EntryInput) (entry c : Config) : Prop where
  resources : ∃ (arg0 arg1 : Name) (index : Nat) (depth : BitVec 32) (site : Site) (rest : List Task),
    c.todo = .stmt (.call [] "frame" [.buffer "toks",.value (.local arg0),.value (.local arg1)] site) :: rest ∧
    index < a.tokenCapacity ∧
    c.frame.read c.state arg0 = .ok (u64 index) ∧
    c.frame.read c.state arg1 = .ok (.bits .w32 depth) ∧
    (∀ addr, TokenRange a index 1 addr → templateWrites a entry addr)

 def FrameSource : Prop :=
  ∀ (a : EntryInput) (entry c : Config) count, TemplatePre a entry →
    Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_947.body :: entry.todo} c →
    c.frame = entry.frame → c.callers = entry.callers →
    LiveFrame LaserFragment.fn_947 c → Tokens a c →
    ∀ dst args site rest, c.todo = .stmt (.call dst "frame" args site) :: rest → FrameFacts a entry c

 theorem frame_site_of_source (interface : SameInterface q) (lookup : q.function "frame" = .ok LaserFragment.fn_946)
    (source : FrameSource) (i : Invocation q LaserFragment.fn_947 LaserFragment.fn_947 TemplatePre)
    (paired : Sync templateWrites [] i c d)
    (pending : c.todo = .stmt (.call dst "frame" args site) :: rest) :
    PreparedSiteData i LiteWire.frameRow templateWrites [] c d := by
  obtain ⟨count,reached⟩ := paired.reached
  have facts := source i.af i.frozen c count i.pre reached paired.frozenEffect.1 paired.frozenEffect.2.1
    (sync_live_frames i paired).1 (resources i paired).2 dst args site rest pending
  obtain ⟨arg0,arg1,index,depth,site',rest',pending',bound,read0,read1,within⟩ := facts.resources
  have policy := sync_flow_call_syntax i paired (Round3.template_oldActivation i.entries.frozenReady)
    returns_certificate policy_certificate scope_certificate pending'
  obtain ⟨tail,nonempty,restEq⟩ := policy.2
  obtain ⟨setup,inputF,inputV,aligned,tail',restF,restV,writes⟩ := frame_prepared_pair_of_sync
    interface lookup i paired (resources i paired).2 (by decide) (by decide) (variant_footprint i)
    arg0 arg1 index depth bound read0 read1 pending'
  have actualRest := (setup.frozen.head_eq pending').2.2.2.2
  have sameTail : tail' = tail := List.append_cancel_right (restF.symm.trans (actualRest.trans restEq))
  subst tail'
  obtain ⟨policyF,policyV⟩ := prepared_pair_scalar_policies i paired setup pending' (by rfl) lookup (by rfl) (by rfl)
    (by intro formal member readonly; simp)
  exact ⟨setup,inputF,inputV,aligned,rfl,tail,nonempty,restF,restV,policyF,policyV,by
    change ∀ addr, LiteWire.frameWrites setup.entry.af setup.entry.frozen addr → templateWrites i.af i.frozen addr
    rw [writes]
    exact within⟩

 theorem prepared_rows_of_frame_source (interface : SameInterface q)
    (atLookup : q.function "at" = .ok LaserFragment.fn_944)
    (frameLookup : q.function "frame" = .ok LaserFragment.fn_946) (source : FrameSource) :
    PreparedSiteRows q LaserFragment.fn_947 TemplatePre templateWrites [] Bool LiteWire.templateCallees (fun _ => True) := by
  intro i c d paired call
  obtain ⟨dst,name,args,site,rest,pending⟩ := call
  have policy := sync_flow_call_syntax i paired (Round3.template_oldActivation i.entries.frozenReady)
    returns_certificate policy_certificate scope_certificate pending
  have named : name = "at" ∨ name = "frame" := by
    have h : ["at","frame"].contains name = true := by
      have h := policy.1
      simp only [callPolicyAllowed,Bool.and_eq_true] at h
      exact h.1.1
    simpa using h
  rcases named with rfl | rfl
  · exact ⟨false,trivial,at_site interface atLookup i paired pending⟩
  · exact ⟨true,trivial,frame_site_of_source interface frameLookup source i paired pending⟩

 theorem call_sites_of_frame_source (interface : SameInterface q)
    (atLookup : q.function "at" = .ok LaserFragment.fn_944)
    (frameLookup : q.function "frame" = .ok LaserFragment.fn_946) (source : FrameSource) :
    CallSites q templateRow (Sync templateWrites []) Bool LiteWire.templateCallees (fun _ => True) :=
  call_sites_of_family_of_prep_rows q _ _ _ _
    (fun i => Round3.template_oldActivation i.entries.frozenReady) _ _ _
    (prepared_rows_of_frame_source interface atLookup frameLookup source)

#print axioms at_site
#print axioms frame_site_of_source
#print axioms call_sites_of_frame_source
end S4Shape.Callee.ScanTemplateSites

namespace S4Shape.V2.ScanJoint.Sites
 theorem template_call_sites_of_frame_source (source : Callee.ScanTemplateSites.FrameSource) : Quoted.Template.CallSites :=
   Callee.ScanTemplateSites.call_sites_of_frame_source interface (by rfl) (by rfl) source
 theorem lite_template_call_sites_of_frame_source (source : Callee.ScanTemplateSites.FrameSource) :
    Callee.CallSites Callee.Lite.program Callee.templateRow (Callee.Sync Callee.templateWrites [])
      Bool Callee.LiteWire.templateCallees (fun _ => True) :=
   Callee.ScanTemplateSites.call_sites_of_frame_source Callee.Lite.interface (by rfl) (by rfl) source
#print axioms template_call_sites_of_frame_source
end S4Shape.V2.ScanJoint.Sites
