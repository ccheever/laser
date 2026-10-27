import S6.Helpers.NumberMantissaIR
import S6.Helpers.NumberExponentIR
import S6.Helpers.NumberPaddingIR

-- @ref LLP 0002.003.001#8-the-s6-pilot — exact numeric histories survive arbitrary enclosing IR continuations.
namespace S6.Pilot.NumberJoint
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {before c : Config}

 theorem mantissa_history_wp (shape : NumberShape a before.state.mem begin finish marker expStart) (hf : finish ≤ a.n)
    (context : NumberContext a before numberMantissaProtected c.frame c.state c.callers)
    (input : Inputs c (mantissaEnv begin finish s)) (bound : s.Bounded begin marker)
    (post : NumericPost)
    (continue_ : ∀ (t : Config) result, NumberContext a before numberMantissaProtected t.frame t.state t.callers →
      Inputs t (mantissaEnv begin finish result) → result.Bounded begin marker → result.pos = marker → MantissaTrace a before.state.mem marker s result →
      post .normal t.frame t.state t.callers) : numberWP a numberPhase3 post c.frame c.state c.callers := by
  change numberWP a numberMantissaLoop post c.frame c.state c.callers
  apply number_wp_atom _ _ (Or.inr (by intro l r h; cases h))
  intro todo
  let d : Config := ⟨c.state,c.frame,todo,c.callers⟩
  obtain ⟨t,result,path,frame,effect,inv,endPos,history⟩ := mantissa_loop_history a before.state.mem begin finish marker expStart shape hf d s
    ⟨context.facts,input,bound,context.effect.memory⟩
  exact ⟨.normal,t,path,continue_ t result (context.next (c := d) frame (checked_callers (c := d) path) effect) inv.2.1 inv.2.2.1 endPos history⟩

 theorem exponent_history_wp (shape : NumberShape a before.state.mem begin finish marker expStart) (hf : finish ≤ a.n)
    (context : NumberContext a before numberProtected c.frame c.state c.callers)
    (input : Inputs c (exponentEnv begin finish s expStart 0 negative)) (post : NumericPost)
    (continue_ : ∀ (t : Config) exponent, NumberContext a before numberProtected t.frame t.state t.callers →
      Inputs t (exponentEnv begin finish s finish exponent negative) → exponent ≤ 655359 → ExponentTrace a before.state.mem finish (expStart,0) (finish,exponent) →
      post .normal t.frame t.state t.callers) : numberWP a numberExpPhase3 post c.frame c.state c.callers := by
  change numberWP a numberExponentLoop post c.frame c.state c.callers
  apply number_wp_atom _ _ (Or.inr (by intro l r h; cases h))
  intro todo
  let d : Config := ⟨c.state,c.frame,todo,c.callers⟩
  obtain ⟨t,result,path,frame,effect,inv,history⟩ := exponent_loop_history a before.state.mem begin finish marker expStart shape hf s negative d expStart 0
    ⟨context.facts,input,Nat.le_refl _,by have := shape.exp_lt; omega,by dsimp; omega,context.effect.memory⟩
  have weaker : AllocReadEffect numberProtected c.frame c.state t.state := number_effect_protect effect (by
    intro name hn; simp only [numberExponentProtected,List.mem_append]; exact Or.inl hn)
  exact ⟨.normal,t,path,continue_ t result (context.next (c := d) frame (checked_callers (c := d) path) weaker) inv.2.1 inv.2.2.2.2.1 history⟩


#print axioms mantissa_history_wp
#print axioms exponent_history_wp
end S6.Pilot.NumberJoint
