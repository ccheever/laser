import S4Shape.V2.ScanJoint.SitesEmitEffect
import S4Shape.V2.ScanMemory.EmitTrace

-- @ref LLP 0002.003#118-s4-the-route — retain emit's exact ordered store trace from its executed body using only contractual storage geometry.
namespace S4Shape.V2.ScanMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open Showcase.FragmentV1.Lexer.Simple S4Shape.EmitProof
set_option maxRecDepth 32768
set_option maxHeartbeats 6000000
theorem variant_emit_trace_storage (ready : FrameReady shapeEmit c) (buffer : c.frame.buffer "toks" = .ok (Simple.tokenBuffer a))
    (storage : InputContract lexerS3 a memory)
    (bounds : EmitBounds a s kind begin finish col available)
    (inputs : Inputs c (emitEnv kind begin finish col s))
    (segment : Segment shapeProgram shapeEmit.body c .returned vs t n) :
    Trace c.state t.state (emitWrites a s kind begin finish col) := by
  let view := {c with state := {c.state with mem := memory}}
  have tokens : V2.EmitProof.VTokens a view := ⟨by rw [input_contract_eq]; exact storage,buffer⟩
  rcases bounds with ⟨hn,hcap,bounded,credit,hkind,hbegin,hfinish,hcol,hroom,havailable⟩
  obtain ⟨env,run,envInputs⟩ := flat_exec a c.state s kind begin finish col available hn hcap bounded credit
    hkind hbegin hfinish hcol hroom havailable
  have shape : c.frame.bindings.map (·.decl) = flatLocals := ready.2.2.1.trans emit_locals
  obtain ⟨exit,path,_,rel,agree⟩ := execStores_sound shapeProgram a c (tokenLookup a)
    (V2.EmitProof.token_lookup_v (before := view) tokens) c shape ready.2.2.2.1 (Simple.agrees_of_inputs inputs)
    (storeRelation_refl c emitProtected) (V2.EmitProof.token_lengths_v (c := view) tokens) run
  have execution : Segment shapeProgram shapeEmit.body c .returned [] exit path.count := by
    simpa only [emit_body,exitOf,valuesOf] using path.segment
  have equal : t = exit := ControlOrder.returned_segment_unique segment execution
  subst t
  apply Trace.endpoint (flat_model_trace (V2.EmitProof.token_nowrap_v tokens) ?_)
    rel.2.2.1 rel.2.2.2.1 rel.2.2.2.2
  intro zero
  have := havailable zero
  have := credit.1
  have := credit.2
  omega


#print axioms variant_emit_trace_storage
end S4Shape.V2.ScanMemory
