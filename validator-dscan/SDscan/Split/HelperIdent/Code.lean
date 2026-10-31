import SDscan.DecodeCheck
import Validator.Lower.VectorBridge
import Validator.Lower.ExecRules

/-! [observed] The exact helper words are quoted below and pinned by kernel
decisions against the frozen image getter. The quote elaborator supplies data,
never evidence.
-- @ref LLP 0002.003#34-producers — literal decoding connects local semantics to the frozen image.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
local instance : Inhabited Instr := ⟨.branch false 0⟩

syntax (name := helperCode) "helper_code%" num num num : term
open Meta Elab Term in
@[term_elab helperCode] unsafe def elabHelperCode : TermElab := fun stx _ => do
  let stage := (⟨stx[1]⟩ : TSyntax `num).getNat
  let start := (⟨stx[2]⟩ : TSyntax `num).getNat
  let count := (⟨stx[3]⟩ : TSyntax `num).getNat
  unless stage < 5 do throwError "invalid stage"
  let stage : Fin 5 := ⟨stage % 5,Nat.mod_lt _ (by decide)⟩
  let mut result : Array Instr := #[]
  for j in [:count] do
    let word ← evalExpr (BitVec 32) (mkApp (mkConst ``BitVec) (mkNatLit 32))
      (mkApp2 (mkConst ``WordTransport.wordAt) (toExpr stage) (mkNatLit (start+j)))
    match Arm64.decode word with
    | some instruction => result := result.push instruction
    | none => throwError "cannot decode helper word {start+j}"
  return toExpr result

def sourceCode : Array Instr := helper_code% 0 1828 66
def targetCode : Array Instr := helper_code% 1 1828 66

theorem source_pin : ∀ j : Fin 66,
    Arm64.decode (WordTransport.wordAt 0 (1828+j.val)) = some sourceCode[j.val]! := by decide +kernel
theorem target_pin : ∀ j : Fin 66,
    Arm64.decode (WordTransport.wordAt 1 (1828+j.val)) = some targetCode[j.val]! := by decide +kernel

def constants : List Instr := (targetCode.toList.drop 7).take 7
def loads : List Instr := (targetCode.toList.drop 14).take 4
def probe : List Instr := (targetCode.toList.drop 14).take 24
def classifier : List Instr := (targetCode.toList.drop 18).take 17
def extractMask : List Instr := (targetCode.toList.drop 35).take 3
def hit : List Instr := (targetCode.toList.drop 41).take 6

theorem probe_split : probe = loads++classifier++extractMask := by decide +kernel

#print axioms source_pin
#print axioms target_pin
end SDscan.Split.HelperIdent
