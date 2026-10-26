import S4Shape.EmitExec
import S4Shape.EmitSafety
import Validator.Showcase.LexerLeaf.Simple.StoreEffects

-- @ref LLP 0002.003#118-s4-the-route — expose exact frozen and variant executions with effects and byte models.
namespace S4Shape.EmitProof
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open Showcase.FragmentV1.Lexer.Simple
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000

def EmitBounds (a : EntryInput) (s : LexState) (kind begin finish col available : Nat) : Prop :=
  a.n ≤ 16777214 ∧ a.tokenCapacity < 2^53 ∧ s.Bounded a ∧ Credit a s.ntok available ∧
  kind ≤ 41 ∧ begin ≤ finish ∧ finish ≤ a.n ∧ 1 ≤ col ∧
  col + (finish-begin) ≤ a.n+1 ∧ (s.nref = 0 → 1 ≤ available)

structure EmitRun (p : Program) (fn : Function) (a : EntryInput) (before : Config)
    (s : LexState) (model : State) where
  exit : Config
  checked : Checked p a fn.body before .returned [] exit
  effect : Effect fn before exit (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) ["s@989.ntok"]
  values : Inputs exit (({s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)}).values "s@989")
  memory : exit.state.mem = model.mem
  initialized : exit.state.initialized = model.initialized

theorem frozen_run (a : EntryInput) (c : Config) (s : LexState) (kind begin finish col available : Nat)
    (ready : FrameReady LaserFragment.fn_933 c) (tokens : Tokens a c)
    (bounds : EmitBounds a s kind begin finish col available)
    (inputs : Inputs c (emitEnv kind begin finish col s)) :
    Nonempty (EmitRun lexerS3 LaserFragment.fn_933 a c s (emitModel a c.state s kind begin finish col)) := by
  rcases bounds with ⟨hn,hcap,bounded,credit,hkind,hbegin,hfinish,hcol,hroom,havailable⟩
  obtain ⟨env,run,envInputs⟩ := emit_exec a c.state s kind begin finish col available hn hcap bounded credit
    hkind hbegin hfinish hcol hroom havailable
  rw [← emit_code] at run
  obtain ⟨t,path,_,rel,agree⟩ := execStores_sound lexerS3 a c (tokenLookup a)
    (token_lookup_sound tokens) c ready.2.2.1 ready.2.2.2.1 (agrees_of_inputs inputs)
    (storeRelation_refl c emitProtected) (token_lengths tokens) run
  have byte : ByteEffect (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) c.state
      (emitModel a c.state s kind begin finish col) := by
    by_cases hz : s.nref = 0
    · simp only [hz,ite_true,emitModel]
      exact storeToken_effect (token_nowrap tokens) (by have := havailable hz; have := credit.2; have := credit.1; omega)
    · simp only [hz,ite_false,emitModel]
      exact ByteEffect.refl _ _
  have effect := effect_of_store ready (segment_callers path.segment) rel byte (mutable := ["s@989.ntok"])
    (by
      intro name hn hm
      have ne : name ≠ "s@989.ntok" := by simpa only [List.mem_singleton] using hm
      simpa [LaserFragment.fn_933,paramNames,emitProtected,ne] using hn)
  refine ⟨⟨t,path,effect,?_,rel.2.2.1,rel.2.2.2.1⟩⟩
  intro pair hp
  exact agree _ _ (envInputs pair hp)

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
    (token_lookup_v tokens) c shape ready.2.2.2.1 (agrees_of_inputs inputs)
    (storeRelation_refl c emitProtected) (token_lengths_v tokens) run
  have checked : Checked shapeProgram a shapeEmit.body c .returned [] t := by
    simpa only [flat_body, exitOf, valuesOf] using path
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
      rw [flat_params] at hn
      simpa [LaserFragment.fn_933,paramNames,emitProtected,ne] using hn)
  refine ⟨⟨t,checked,effect,?_,rel.2.2.1,rel.2.2.2.1⟩⟩
  intro pair hp
  exact agree _ _ (envInputs pair hp)

#print axioms frozen_run
#print axioms variant_run
end S4Shape.EmitProof
