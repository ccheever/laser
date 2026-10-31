import SDscan.Split.Quote.SourceFacts
import SShape.Split.Control.MacroFrame

/-! [inferred] A finite control/data certificate for the open-quote flag.
Only word 3668 enters this region from outside; it sets x21 to zero. The
quote-closing edge leaves the region before setting x21 to one.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive the delimiter-state invariant from real predecessor edges.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

def zeroRegion (i : Nat) : Bool := decide (3669 ≤ i ∧ i < 3719 ∧ i ≠ 3678 ∧ i ≠ 3679)

def preserves21 (instruction : Instr) : Bool :=
  SShape.Split.Control.noWriteback instruction && match SPromote.Static.effects instruction with
    | some summary => !(summary.definitions.contains 21)
    | none => false

theorem preserves21_sound (instruction : Instr) (checked : preserves21 instruction = true) (state : Arm64.State) :
    (Arm64.exec instruction state).x 21 = state.x 21 := by
  obtain ⟨writeback,effects⟩ := Bool.and_eq_true_iff.mp checked
  cases actual : SPromote.Static.effects instruction with
  | none => simp [actual] at effects
  | some summary =>
    have absent : 21 ∉ summary.definitions := by
      intro member
      have found : summary.definitions.contains 21 = true := List.contains_iff_mem.mpr member
      simp only [actual,found,Bool.not_true] at effects
      contradiction
    exact SPromote.SummarySound.register_frame instruction summary actual
      (SShape.Split.Control.noWriteback_sound instruction writeback) state 21 absent

def zeroPointCheck (i : Nat) : Bool :=
  (Dead.next i).all fun j => !zeroRegion j || (i == 3668) || (zeroRegion i && preserves21 (Dead.code i))

def zeroChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4359-64*chunk))).all fun k => zeroPointCheck (64*chunk+k)

end SDscan.Split.Quote
