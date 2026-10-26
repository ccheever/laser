import S4Shape.EmitRuns
import S4Shape.V2.EmitSafety
import Validator.Showcase.LexerLeaf.Simple.StoreEffects

-- @ref LLP 0002.003#118-s4-the-route — expose exact frozen and variant executions with effects and byte models.
namespace S4Shape.V2.EmitProof
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open Showcase.FragmentV1.Lexer.Simple S4Shape.EmitProof
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000

theorem variant_run (a : EntryInput) (c : Config) (s : LexState) (kind begin finish col available : Nat)
    (ready : FrameReady shapeEmit c) (tokens : VTokens a c)
    (bounds : EmitBounds a s kind begin finish col available)
    (inputs : Inputs c (emitEnv kind begin finish col s)) :
    Nonempty (EmitRun shapeProgram shapeEmit a c s (flatModel a c.state s kind begin finish col)) := by
  rcases bounds with ⟨hn,hcap,bounded,credit,hkind,hbegin,hfinish,hcol,hroom,havailable⟩
  obtain ⟨env,run,envInputs⟩ := flat_exec a c.state s kind begin finish col available hn hcap bounded credit
    hkind hbegin hfinish hcol hroom havailable
  have shape : c.frame.bindings.map (·.decl) = flatLocals := ready.2.2.1.trans flat_locals
  obtain ⟨t,path,_,rel,agree⟩ := execStores_sound shapeProgram a c (tokenLookup a)
    (token_lookup_v tokens) c shape ready.2.2.2.1 (Simple.agrees_of_inputs inputs)
    (storeRelation_refl c emitProtected) (token_lengths_v tokens) run
  have checked : Checked shapeProgram a shapeEmit.body c .returned [] t := by
    simpa only [V2.shapeEmit,flat_body, exitOf, valuesOf] using path
  have byte : ByteEffect (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) c.state
      (flatModel a c.state s kind begin finish col) := by
    by_cases hz : s.nref = 0
    · simp only [hz,ite_true,flatModel]
      exact storeToken_effect (token_nowrap_v tokens) (by have := havailable hz; have := credit.2; have := credit.1; omega)
    · simp only [hz,ite_false,flatModel]
      exact ByteEffect.refl _ _
  have effect := effect_of_store ready (segment_callers path.segment) rel byte (mutable := ["s@989.ntok"])
    (by
      intro name hn hm
      have ne : name ≠ "s@989.ntok" := by simpa only [List.mem_singleton] using hm
      rw [V2.shapeEmit,flat_params] at hn
      simpa [LaserFragment.fn_933,paramNames,emitProtected,ne] using hn)
  refine ⟨⟨t,checked,effect,?_,rel.2.2.1,rel.2.2.2.1⟩⟩
  intro pair hp
  exact agree _ _ (envInputs pair hp)

#print axioms variant_run
end S4Shape.V2.EmitProof
