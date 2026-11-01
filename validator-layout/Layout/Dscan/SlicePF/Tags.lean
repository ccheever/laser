import Layout.Dscan.SlicePF.Static

/-! [inferred] The history environment keeps the frame base as ordinary data.
No equality between environments at control-flow joins is assumed.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — track the supplied classifier's actual environment update.
-/
namespace Layout.Dscan.SlicePF
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem set_data6 (env : AddressUse.Env) (rd : Reg) (data : tag env 6 = .data) :
    tag (set env rd .data) 6 = .data := by
  change (if 6 = rd.toNat then Kind.data else env 6) = .data
  change env 6 = .data at data
  split
  · rfl
  · exact data

theorem set_other6 (env : AddressUse.Env) (rd : Reg) (kind : Kind) (other : rd ≠ 6) :
    tag (set env rd kind) 6 = tag env 6 := by
  have unequal : (6 : Nat) ≠ rd.toNat := by
    intro same
    apply other
    apply BitVec.eq_of_toNat_eq
    exact same.symm
  change (if 6 = rd.toNat then kind else env 6) = env 6
  simp only [unequal,ite_false]

theorem afterPure_data6 (env : AddressUse.Env) (i : Instr) (data : tag env 6 = .data) :
    tag (afterPure env i) 6 = .data := by
  unfold afterPure
  split
  · exact set_data6 env _ data
  · exact data

theorem afterRule_data6 (env : AddressUse.Env) (i : Instr) (rule : Rule)
    (data : tag env 6 = .data) (safe : noPool6 i = true) :
    tag (afterRule env i rule) 6 = .data := by
  cases rule with
  | pure => exact afterPure_data6 env i data
  | restore | call =>
    simpa only [afterRule,set_other6 env 30 .link (by decide)] using data
  | load | poolLoad =>
    cases i <;> try exact data
    case memory load size rt rn mode =>
      simp only [afterRule]
      split
      · exact data
      · exact set_data6 env rt data
  | poolAdr =>
    cases i <;> try exact data
    case adr page rd off =>
      have other : rd ≠ 6 := of_decide_eq_true safe
      simpa only [afterRule,set_other6 env rd .pool other] using data
  | poolAdd =>
    cases i <;> try exact data
    case addSub width sub flags rd rn operand =>
      have other : rd ≠ 6 := of_decide_eq_true safe
      simpa only [afterRule,set_other6 env rd .pool other] using data
  | literal =>
    cases i <;> try exact data
    case literal vector rt off =>
      cases vector
      · exact set_data6 env rt data
      · exact data
  | save | store | jump | ret | condition => exact data

theorem afterIndexed_data6 (env : AddressUse.Env) (i : Instr) (rule : IndexedRule)
    (data : tag env 6 = .data) : tag (afterIndexed env i rule) 6 = .data := by
  cases rule with
  | store => exact data
  | load | poolLoad =>
    cases i <;> try exact data
    case memory load size rt rn mode =>
      simp only [afterIndexed]
      split
      · exact data
      · exact set_data6 env rt data

theorem siteAfter_data6 (env : AddressUse.Env) (i : Instr)
    (data : tag env 6 = .data) (safe : noPool6 i = true) :
    tag (siteAfter env i) 6 = .data := by
  unfold siteAfter
  split
  · exact afterRule_data6 env i _ data safe
  · exact afterIndexed_data6 env i _ data

#print axioms siteAfter_data6
end Layout.Dscan.SlicePF
