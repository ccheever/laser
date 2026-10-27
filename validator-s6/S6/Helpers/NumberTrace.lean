import S6.Helpers.History
import Validator.Showcase.LexerLeaf.Scanners.NumberOverflows

-- @ref LLP 0002.003.001#8-the-s6-pilot — numeric helper histories retain value computation beyond the frozen safety-only summary.
namespace S6.Pilot.NumberJoint
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

inductive ModelTrace {σ : Type} (admit : σ → Prop) (step : σ → σ) : σ → σ → Prop where
  | refl : ModelTrace admit step s s
  | snoc (prior : ModelTrace admit step first s) (more : admit s) : ModelTrace admit step first (step s)

abbrev MantissaTrace (a : EntryInput) (mem : Mem) (marker : Nat) :=
  ModelTrace (fun s : Mantissa => s.pos < marker)
    (fun s => mantissaStep s (byteAt a mem s.pos) (thresholdValue s.significant))

abbrev ExponentTrace (a : EntryInput) (mem : Mem) (finish : Nat) :=
  ModelTrace (fun x : Nat × Nat => x.1 < finish)
    (fun x => (x.1+1,exponentStep x.2 (byteAt a mem x.1)))

def numberAnswer (s : Mantissa) (exponent : Int) : Bool :=
  if numberOrder s exponent != 309 then numberOrder s exponent > 309
  else if s.comparison == 0 && s.significant < 309 then false else s.comparison ≥ 0

def Meaning (a : EntryInput) (mem : Mem) (begin finish : Nat) (result : Bool) : Prop :=
  ∃ marker expStart s, NumberShape a mem begin finish marker expStart ∧
    MantissaTrace a mem marker (numberInitial begin) s ∧ s.pos = marker ∧ s.Bounded begin marker ∧
    ((s.significant = 0 ∧ result = false) ∨ ∃ exponent,
      s.significant ≠ 0 ∧ ExponentTrace a mem finish (expStart,0) (finish,exponent) ∧ exponent ≤ 655359 ∧
      result = numberAnswer s (if numberNegative a mem (marker+1) then -(exponent : Int) else exponent))

end S6.Pilot.NumberJoint
