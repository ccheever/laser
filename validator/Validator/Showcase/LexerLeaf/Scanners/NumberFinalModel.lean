import Validator.Showcase.LexerLeaf.Scanners.NumberInitCertificates
import Validator.Showcase.LexerLeaf.Scanners.NumberContext
import Validator.Showcase.LexerLeaf.Scanners.NumberPost
import Validator.Showcase.LexerLeaf.Scanners.NumberMantissaLoop
import Validator.Showcase.LexerLeaf.Scanners.NumberExponentLoop
import Validator.Showcase.LexerLeaf.Scanners.NumberPaddingLoop

/-!
[inferred] Numeric phase posts retain the original caller's exact byte and cell footprint.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — full numeric summary composition.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
variable {a : EntryInput} {before c t : Config}

def numberResultPost (a : EntryInput) (before : Config) (length : Nat) : NumericPost := fun flow f st callers =>
  ∃ b, flow = .returned [.bool b] ∧ NumberCounters (numericConfig f st callers) length ∧
    Effect LaserFragment.fn_938 before (numericConfig f st callers) (fun _ => False)

 theorem number_context_effect (ready : FrameReady LaserFragment.fn_938 before)
    (context : NumberContext a before numberProtected f st callers) :
    Effect LaserFragment.fn_938 before (numericConfig f st callers) (fun _ => False) :=
  effect_of_alloc_read ready context.frame context.scope context.effect

 theorem number_context_params (h : NumberContext a before readonly c.frame c.state c.callers)
    (subset : ∀ name ∈ numberProtected, name ∈ readonly) :
    NumberContext a before numberProtected c.frame c.state c.callers := h.protect subset

 theorem number_mantissa_wp (shape : NumberShape a before.state.mem begin finish marker expStart) (hf : finish ≤ a.n)
    (context : NumberContext a before numberMantissaProtected c.frame c.state c.callers)
    (input : Inputs c (mantissaEnv begin finish s)) (bound : s.Bounded begin marker)
    (post : NumericPost)
    (continue_ : ∀ (t : Config) result, NumberContext a before numberMantissaProtected t.frame t.state t.callers →
      Inputs t (mantissaEnv begin finish result) → result.Bounded begin marker → result.pos = marker →
      post .normal t.frame t.state t.callers) : numberWP a numberPhase3 post c.frame c.state c.callers := by
  change numberWP a numberMantissaLoop post c.frame c.state c.callers
  apply number_wp_atom _ _ (Or.inr (by intro l r h; cases h))
  intro todo
  let d : Config := ⟨c.state,c.frame,todo,c.callers⟩
  obtain ⟨t,result,path,frame,effect,inv,endPos⟩ := number_mantissa_loop a before.state.mem begin finish marker expStart shape hf d s
    ⟨context.facts,input,bound,context.effect.memory⟩
  exact ⟨.normal,t,path,continue_ t result (context.next (c := d) frame (checked_callers (c := d) path) effect) inv.2.1 inv.2.2.1 endPos⟩

 theorem number_exponent_wp (shape : NumberShape a before.state.mem begin finish marker expStart) (hf : finish ≤ a.n)
    (context : NumberContext a before numberProtected c.frame c.state c.callers)
    (input : Inputs c (exponentEnv begin finish s expStart 0 negative)) (post : NumericPost)
    (continue_ : ∀ (t : Config) exponent, NumberContext a before numberProtected t.frame t.state t.callers →
      Inputs t (exponentEnv begin finish s finish exponent negative) → exponent ≤ 655359 →
      post .normal t.frame t.state t.callers) : numberWP a numberExpPhase3 post c.frame c.state c.callers := by
  change numberWP a numberExponentLoop post c.frame c.state c.callers
  apply number_wp_atom _ _ (Or.inr (by intro l r h; cases h))
  intro todo
  let d : Config := ⟨c.state,c.frame,todo,c.callers⟩
  obtain ⟨t,result,path,frame,effect,inv⟩ := number_exponent_loop a before.state.mem begin finish marker expStart shape hf s negative d expStart 0
    ⟨context.facts,input,Nat.le_refl _,by have := shape.exp_lt; omega,by dsimp; omega,context.effect.memory⟩
  have weaker : AllocReadEffect numberProtected c.frame c.state t.state := number_effect_protect effect (by
    intro name hn; simp only [numberExponentProtected,List.mem_append]; exact Or.inl hn)
  exact ⟨.normal,t,path,continue_ t result (context.next (c := d) frame (checked_callers (c := d) path) weaker) inv.2.1 inv.2.2.2.2.1⟩

#print axioms number_mantissa_wp
#print axioms number_exponent_wp
end Validator.Showcase.FragmentV1.Lexer.Scanners
