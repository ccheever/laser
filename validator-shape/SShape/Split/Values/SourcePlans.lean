import SShape.Split.Values.MacroPaths

-- @ref LLP 0002.003#34-producers — quote each short path separately and kernel-check its identity.
namespace SShape.Split.Values.MacroPaths
open Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
syntax (name := oneValuePlan) "one_value_plan%" num num : term
open Meta Elab Term in
@[term_elab oneValuePlan] unsafe def elabOneValuePlan : TermElab := fun stx _ => do
  let number := (⟨stx[1]⟩ : TSyntax `num).getNat
  let band := (⟨stx[2]⟩ : TSyntax `num).getNat
  let value ← evalExpr Plan (mkConst ``Plan) (mkApp2 (mkConst ``plan) (mkNatLit number) (mkNatLit band))
  return toExpr value

def p00 : Plan := one_value_plan% 0 0
theorem p00_eq : p00 = plan 0 0 := by decide +kernel
def p01 : Plan := one_value_plan% 0 1
theorem p01_eq : p01 = plan 0 1 := by decide +kernel
def p02 : Plan := one_value_plan% 0 2
theorem p02_eq : p02 = plan 0 2 := by decide +kernel
def p03 : Plan := one_value_plan% 0 3
theorem p03_eq : p03 = plan 0 3 := by decide +kernel
def p04 : Plan := one_value_plan% 0 4
theorem p04_eq : p04 = plan 0 4 := by decide +kernel
def p05 : Plan := one_value_plan% 0 5
theorem p05_eq : p05 = plan 0 5 := by decide +kernel
def p06 : Plan := one_value_plan% 0 6
theorem p06_eq : p06 = plan 0 6 := by decide +kernel
def p07 : Plan := one_value_plan% 0 7
theorem p07_eq : p07 = plan 0 7 := by decide +kernel
def p08 : Plan := one_value_plan% 0 8
theorem p08_eq : p08 = plan 0 8 := by decide +kernel
def p10 : Plan := one_value_plan% 1 0
theorem p10_eq : p10 = plan 1 0 := by decide +kernel
def p11 : Plan := one_value_plan% 1 1
theorem p11_eq : p11 = plan 1 1 := by decide +kernel
def p12 : Plan := one_value_plan% 1 2
theorem p12_eq : p12 = plan 1 2 := by decide +kernel
def p13 : Plan := one_value_plan% 1 3
theorem p13_eq : p13 = plan 1 3 := by decide +kernel
def p14 : Plan := one_value_plan% 1 4
theorem p14_eq : p14 = plan 1 4 := by decide +kernel
def p15 : Plan := one_value_plan% 1 5
theorem p15_eq : p15 = plan 1 5 := by decide +kernel
def p16 : Plan := one_value_plan% 1 6
theorem p16_eq : p16 = plan 1 6 := by decide +kernel
def p17 : Plan := one_value_plan% 1 7
theorem p17_eq : p17 = plan 1 7 := by decide +kernel
def p18 : Plan := one_value_plan% 1 8
theorem p18_eq : p18 = plan 1 8 := by decide +kernel
def p20 : Plan := one_value_plan% 2 0
theorem p20_eq : p20 = plan 2 0 := by decide +kernel
def p21 : Plan := one_value_plan% 2 1
theorem p21_eq : p21 = plan 2 1 := by decide +kernel
def p22 : Plan := one_value_plan% 2 2
theorem p22_eq : p22 = plan 2 2 := by decide +kernel
def p23 : Plan := one_value_plan% 2 3
theorem p23_eq : p23 = plan 2 3 := by decide +kernel
def p24 : Plan := one_value_plan% 2 4
theorem p24_eq : p24 = plan 2 4 := by decide +kernel
def p25 : Plan := one_value_plan% 2 5
theorem p25_eq : p25 = plan 2 5 := by decide +kernel
def p26 : Plan := one_value_plan% 2 6
theorem p26_eq : p26 = plan 2 6 := by decide +kernel
def p27 : Plan := one_value_plan% 2 7
theorem p27_eq : p27 = plan 2 7 := by decide +kernel
def p28 : Plan := one_value_plan% 2 8
theorem p28_eq : p28 = plan 2 8 := by decide +kernel
def p30 : Plan := one_value_plan% 3 0
theorem p30_eq : p30 = plan 3 0 := by decide +kernel
def p31 : Plan := one_value_plan% 3 1
theorem p31_eq : p31 = plan 3 1 := by decide +kernel
def p32 : Plan := one_value_plan% 3 2
theorem p32_eq : p32 = plan 3 2 := by decide +kernel
def p33 : Plan := one_value_plan% 3 3
theorem p33_eq : p33 = plan 3 3 := by decide +kernel
def p34 : Plan := one_value_plan% 3 4
theorem p34_eq : p34 = plan 3 4 := by decide +kernel
def p35 : Plan := one_value_plan% 3 5
theorem p35_eq : p35 = plan 3 5 := by decide +kernel
def p36 : Plan := one_value_plan% 3 6
theorem p36_eq : p36 = plan 3 6 := by decide +kernel
def p37 : Plan := one_value_plan% 3 7
theorem p37_eq : p37 = plan 3 7 := by decide +kernel
def p38 : Plan := one_value_plan% 3 8
theorem p38_eq : p38 = plan 3 8 := by decide +kernel
end SShape.Split.Values.MacroPaths
