import SDscan.Split.InlineIdent.Origins.Check

/-! [inferred] Small aligned frame atoms and word offsets used by the memory interpreter.
-- @ref LLP 0002.003#34-producers — check numeric metadata separately from semantic transfer.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def originAtomBounds (fact : OriginFact) : Bool :=
  match fact.exact with
  | some (.frame offset) => decide (offset%8 = 0 ∧ offset < 2^32)
  | _ => true

def originDataBounds : Bool := originData.facts.all originAtomBounds

def originMemoryForm : Instr → Bool
  | .memory load size rt rn mode =>
      (if rn == 6 then true else decide (rt.toNat ≠ 30)) &&
      (match size,mode with
       | .x,.offset offset => decide (offset.toNat%8 = 0 ∧ offset.toNat < 2^32)
       | _,_ => true)
  | _ => true

def originArithmeticForm : Instr → Bool
  | .addSub .x64 _ _ _ _ (.imm _) => true
  | .addSub .x64 _ _ _ _ (.shifted _ .lsl 0) => true
  | .addSub .x64 .. => false
  | .memory false .x _ _ (.offset _) => true
  | .memory false .x .. => false
  | _ => true

def originMemoryFormChunk (chunk : Nat) : Bool :=
  (List.range (min 512 (4359-512*chunk))).all fun offset =>
    originMemoryForm (SShape.Certificate.target (512*chunk+offset)) &&
      originArithmeticForm (SShape.Certificate.target (512*chunk+offset))

#eval IO.println s!"Frame atoms valid: {originDataBounds}; invalid source memory forms: {(List.range 4359).filter (fun i => !(originMemoryForm (SShape.Certificate.target i) && originArithmeticForm (SShape.Certificate.target i)))}"
end SDscan.Split.InlineIdent
