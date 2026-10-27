import SInline.EmitCall
import SInline.StoreEffects
import SInline.EffectProjection

-- @ref LLP 0002.003#118-s4-the-route — keep the real cloned emit's complete caller effect for joint-relation composition.
namespace SInline.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple
open S4Shape.EmitProof
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000

 theorem target_modes (site : Call) : (targetFunction site).params = (sourceFunction site).params := by
   unfold targetFunction sourceFunction
   split <;> rfl

 theorem original_parameters (site : Call) : ∀ n ∈ (sourceFunction site).params.flatMap paramNames,
    n ∈ (sourceFunction site).locals.map (·.name) := by
   unfold sourceFunction
   split <;> decide +kernel

 theorem emit_effect_with_resources (site : Call) (cert : EmitCertificate site)
    (a : EntryInput) (c : Config) (s : LexState) (kind begin finish col available : Nat)
    (live : LiveFrame (targetFunction site) c)
    (stateInputs : Inputs c (Alpha.renameEnv cert.expansion.name (s.values "s@989")))
    (arguments : ∀ item ∈ emitSnapshotItems cert.expansion kind begin finish col,
      Showcase.FragmentV1.eval c.frame c.state item.expression = .ok item.value)
    (lookup : StoreLookupSound inlineProgram a c.frame (tokenLookup a))
    (lengths : ∀ n, Sound (tokenLengths a n) (Showcase.FragmentV1.eval c.frame c.state (.len n)))
    (nowrap : (tokenRegion a).NoWrap) (bounds : EmitBounds a s kind begin finish col available) :
    ∃ final, Checked inlineProgram a site.expanded c .normal [] final ∧
      Effect (targetFunction site) c final
        (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) [cert.expansion.name "s@989.ntok"] ∧
      final.state.mem = (flatModel a c.state s kind begin finish col).mem ∧
      final.state.initialized = (flatModel a c.state s kind begin finish col).initialized ∧
      final.state.accesses = (flatModel a c.state s kind begin finish col).accesses ∧
      Inputs final (({s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)}).values "s@989" |>.map
        fun (n,v) => (cert.expansion.name n,v)) ∧
      (∀ n ∈ protectedCaller site cert.expansion, final.frame.read final.state n = c.frame.read c.state n) := by
   obtain ⟨final,checked,_frame,_keep,memory,initialized,accesses,inputs,model⟩ :=
     emit_call_with_resources site cert a c s kind begin finish col available live.shape live.distinct stateInputs arguments lookup lengths bounds
   have bytes : ByteEffect (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) c.state
       (flatModel a c.state s kind begin finish col) := by
     by_cases zero : s.nref = 0
     · simp only [zero,ite_true,flatModel]
       exact storeToken_effect nowrap (by
         have credit := bounds.2.2.2.1
         have available_ := bounds.2.2.2.2.2.2.2.2.2 zero
         have capacity := credit.1
         have room := credit.2
         omega)
     · simp only [zero,ite_false,flatModel]
       exact ByteEffect.refl _ _
   have effect := StoreEffects.effect live (checked_callers checked) model bytes (mutable := [cert.expansion.name "s@989.ntok"])
     (by
       intro name member immutable
       apply List.mem_filter.mpr
       constructor
       · exact original_parameters site name (by simpa only [target_modes] using member)
       · have other : name ≠ cert.expansion.name "s@989.ntok" := by simpa only [List.mem_singleton] using immutable
         simpa only [bne_iff_ne] using other)
   exact ⟨final,checked,effect,memory,initialized,accesses,inputs,_keep⟩


 theorem emit_call_effect (site : Call) (cert : EmitCertificate site)
    (a : EntryInput) (c : Config) (s : LexState) (kind begin finish col available : Nat)
    (live : LiveFrame (targetFunction site) c)
    (stateInputs : Inputs c (Alpha.renameEnv cert.expansion.name (s.values "s@989")))
    (arguments : ∀ item ∈ emitSnapshotItems cert.expansion kind begin finish col,
      Showcase.FragmentV1.eval c.frame c.state item.expression = .ok item.value)
    (tokens : Tokens a c) (bounds : EmitBounds a s kind begin finish col available) :
    ∃ final, Checked inlineProgram a site.expanded c .normal [] final ∧
      Effect (targetFunction site) c final
        (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) [cert.expansion.name "s@989.ntok"] ∧
      final.state.mem = (flatModel a c.state s kind begin finish col).mem ∧
      final.state.initialized = (flatModel a c.state s kind begin finish col).initialized ∧
      final.state.accesses = (flatModel a c.state s kind begin finish col).accesses ∧
      Inputs final (({s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)}).values "s@989" |>.map
        fun (n,v) => (cert.expansion.name n,v)) ∧
      (∀ n ∈ protectedCaller site cert.expansion, final.frame.read final.state n = c.frame.read c.state n) :=
  emit_effect_with_resources site cert a c s kind begin finish col available live stateInputs arguments
    (store_lookup_inline a c tokens) (token_lengths tokens) (token_nowrap tokens) bounds

#print axioms emit_effect_with_resources
#print axioms emit_call_effect
end SInline.Sites
