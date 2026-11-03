import Validator.Arm64.Decode
import Lean

/-! [inferred] Freeze only the fixed decoder inventory, retaining every parser.
The metaprogram proposes literal fields and parser names; `forms_eq` checks
the complete list, including functions, by kernel definitional equality.
-- @ref LLP 0010.002#2-choices — prove shared work once before changing representations.
-/
namespace CheckCostLayout.FrozenForms
open Lean Meta Elab Term Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

syntax (name := frozenFormsMacro) "frozen_forms%" : term
@[term_elab frozenFormsMacro] unsafe def elabForms : TermElab := fun _ _ => do
  let env ← getEnv
  let mut values := []
  for f in forms do
    let parser := if f.family == "mem-register" then "decodeMemoryWithSXTX"
      else if f.family.startsWith "mem-" || ["pair","literal","structure"].contains f.family then "decodeMemory"
      else if ["add-imm","add-shift","add-extend","logic-shift","logic-imm","wide",
        "bitfield","alu-reg","multiply","alu-unary","adr"].contains f.family then "decodeALU"
      else if ["compare-branch","ccmp","select","branch","cond-branch","test-branch","reg-branch"].contains f.family then "decodeControl"
      else "decodeNeon"
    let some (name, _) := env.constants.toList.find? (fun (n,_) =>
        n.toString.endsWith (".Validator.Arm64." ++ parser))
      | throwError "parser not found: {parser}"
    values := values ++ [mkApp5 (mkConst ``Form.mk) (toExpr f.name) (toExpr f.family)
      (toExpr f.mask) (toExpr f.bits) (mkConst name)]
  mkListLit (mkConst ``Form) values

def frozenForms : List Form := frozen_forms%

theorem forms_eq : forms = frozenForms := by rfl

def decodeFrozen (word : BitVec 32) : Option Instr :=
  (frozenForms.findSome? fun f =>
    if word &&& f.mask == f.bits then (f.parse word).map (f.name, ·) else none).map Prod.snd

theorem decodeFrozen_eq (word : BitVec 32) : decodeFrozen word = decode word := by
  unfold decodeFrozen decode decodeWithForm
  rw [forms_eq]
  rfl

#print axioms forms_eq
#print axioms decodeFrozen_eq

end CheckCostLayout.FrozenForms
