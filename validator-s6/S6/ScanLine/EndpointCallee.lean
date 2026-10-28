import S6.ScanLine.NumericCallee
import Validator.Showcase.LexerCore.ScanEndpointSites

/-!
[inferred] Both endpoint callees use the same numeric/footprint adapter. Their
normal joints are projections of Callees, and their IR bounds are existing S3
specifications. No helper normal or trap proof is duplicated here.
-- @ref LLP 0002.003.001#8-the-s6-pilot — conditional endpoint call composition.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

def endpointSurface : EndpointHelper → Surface.Function
  | .ident => identEnd
  | .vendor => vendorEnd

def endpointContract (which : EndpointHelper) : Joint.EntryContract :=
  Joint.Entry.slice which.first which.last "start" "limit" (endpointSurface which)

theorem slice_plain : Plain.ContextOK (sliceEntry surface s a "start" "limit" begin finish).context := by
  intro pair member
  simp only [sliceEntry,calleeScope,callEntry,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl
  · trivial
  · exact ⟨rfl,rfl⟩
  · exact ⟨rfl,rfl⟩

theorem endpoint_callee_spec (callees : Callees) (which : EndpointHelper) (a : EntryInput) (c : Config) (entry : Scope)
    (begin finish : Nat) (ready : FrameReady which.fn c)
    (src : Source a c) (ordered : begin ≤ finish) (bound : finish ≤ a.n)
    (inputs : Inputs c [(which.first,u64 begin),(which.last,u64 finish)])
    (contract : endpointContract which a {c with callers := stoppedCallers c.callers} entry)
    (plain : Plain.ContextOK entry.context) :
    ∃ (value : Nat) (t : Config) (final : Scope),
      Checked lexerS3 a which.fn.body c .returned [u64 value] {t with callers := c.callers} ∧
      t.frame = c.frame ∧ EndpointGuarantee which a c.state.mem begin finish value ∧
      Effect which.fn c {t with callers := c.callers} (fun _ => False) ∧
      BodyPath fullLayouts fullProgram (endpointSurface which).body entry (.returned (Val.nat .size value)) final ∧
      final.context.heap = entry.context.heap := by
  have contractCopy := contract
  obtain ⟨_,_,_,_,_,_,_,_,_,_,heap⟩ := contractCopy

  let guarded := {c with callers := stoppedCallers c.callers}
  have specification : ∃ values t,
      Checked lexerS3 a which.fn.body guarded .returned values t ∧
      ∃ n, values = [u64 n] ∧ EndpointGuarantee which a c.state.mem begin finish n ∧
        Effect which.fn guarded t (fun _ => False) := by
    obtain ⟨mode,values,t,count,segment,post,safe,immutable⟩ :=
      endpoint_summary (helper_summaries a) which guarded begin finish which.fn (endpoint_lookup which) guarded
        ⟨ready.1,⟨rfl,frame_ready_stopped ready⟩,src,ordered,bound,inputs⟩
    cases mode <;> simp only [Posts.at,returns] at post
    obtain ⟨⟨value,equal,guarantee⟩,effect⟩ := post
    exact ⟨values,t,⟨count,segment,safe,immutable⟩,value,equal,guarantee,effect⟩
  have normal : Joint.Normal which.fn (endpointSurface which) (endpointContract which) := by
    cases which
    · exact callees.ident_end_joint.1
    · exact callees.vendor_end_joint.1
  have signature : (endpointSurface which).result = some (.int .size) := by cases which <;> rfl
  have code : Plain.bodyOK (endpointSurface which).body = true := by cases which <;> cbv
  have actualContract : endpointContract which a guarded entry := contract
  exact numeric_callee_spec normal a c entry ready actualContract signature rfl plain code heap specification

#print axioms endpoint_callee_spec
end S6.ScanLine
