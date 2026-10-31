import SDscan.Split.InlineIdent.Origins.Hardware

/-! [inferred] Finite source forms needed by the specialized origin semantics.
-- @ref LLP 0002.003#34-producers — do not generalize transfers to unsupported stack or zero-register forms.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def originTransferForm (instruction : Instr) : Bool :=
  originHardwareForm instruction && match instruction with
  | .addSub .x64 subtract flags d source (.imm _) =>
      decide (source.toNat < 31 ∧ (flags = false ∨ (subtract = true ∧ d = 31)))
  | .addSub .x64 subtract flags d source (.shifted _ .lsl 0) =>
      decide (source.toNat < 31 ∧ (flags = false ∨ (subtract = true ∧ d = 31)))
  | .addSub .x64 true true 31 source _ => decide (source.toNat < 31)
  | .bitfield .x64 false _ _ 0 top => decide (top = 7 ∨ top = 31)
  | .select .x64 .csinc d 31 31 _ => decide (d.toNat < 31)
  | _ => true

def originFormChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4359-64*chunk))).all fun offset =>
    originTransferForm (SShape.Certificate.target (64*chunk+offset))

#eval IO.println s!"Origin unsupported source forms: {(List.range 4359).filter (fun i => !originTransferForm (SShape.Certificate.target i))}"
end SDscan.Split.InlineIdent
