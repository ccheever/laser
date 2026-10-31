import SDscan.DecodeCheck
import SDscan.SourceWitness
import Validator.Lower.Instructions

/-! [observed] Small literal instruction regions for the frozen inline site.
The elaborator proposes decoded data; `source_pin` and `target_pin` check it.
-- @ref LLP 0002.003#34-producers — keep proposals separate from kernel checks.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

syntax (name := inlineCode) "inline_code% " num num num : term
open Meta Elab Term in
@[term_elab inlineCode] unsafe def elabInlineCode : TermElab := fun stx _ => do
  let stage := stx[1].isNatLit?.get!
  let start := stx[2].isNatLit?.get!
  let count := stx[3].isNatLit?.get!
  unless stage < 5 do throwError "invalid stage"
  let mut code : Array Arm64.Instr := #[]
  for i in [:count] do
    match Arm64.decode (WordTransport.wordAt (Fin.ofNat 5 stage) (start+i)) with
    | some instruction => code := code.push instruction
    | none => throwError "undecodable inline word {start+i}"
  return toExpr code

def sourceCode : Array Arm64.Instr := inline_code% 1 3360 86
def targetCode : Array Arm64.Instr := inline_code% 2 3360 43

def pinned (stage : Fin 5) (start : Nat) (code : Array Arm64.Instr) : Bool :=
  (List.range code.size).all fun i =>
    decide (Arm64.decode ((imageAt stage).words[start+i]!) = code[i]?)

theorem source_checked : pinned 1 3360 sourceCode = true := by decide +kernel
theorem target_checked : pinned 2 3360 targetCode = true := by decide +kernel

def classifierCode : List Arm64.Instr := (targetCode.toList.drop 14).take 17
def maskCode : List Arm64.Instr := (targetCode.toList.drop 31).take 3
def setupCode : List Arm64.Instr := (targetCode.toList.drop 3).take 7
def loadCode : List Arm64.Instr := (targetCode.toList.drop 10).take 4
def hitCode : List Arm64.Instr := (targetCode.toList.drop 37).take 6

end SDscan.Split.InlineIdent
