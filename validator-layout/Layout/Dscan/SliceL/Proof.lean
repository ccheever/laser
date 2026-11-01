import Layout.Dscan.SliceL.Call
import Layout.Dscan.SliceL.Return

/-! [observed] Slice L proves exactly the frozen link-step statement.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — assemble BL, internal RET and final external RET against the shared frozen relation.
-/
namespace Layout.Dscan.SliceL
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem proof : StepSlice .link := by
  intro adapters c checked e p run typing _policy k s t s' i before related decoded stepped kind
  cases i <;> try (simp [stepClass] at kind)
  case branch link off =>
    cases link
    · simp at kind
    · exact call adapters c checked e p run typing k s t s' off before related decoded stepped
  case branchReg rn ret =>
    have checkedSite := (typing.step k before s (.branchReg rn ret) related.reached decoded).1
    have operands : rn = 30 ∧ ret = true ∧ tag (typing.env k) 30 = .link := by
      simpa [siteCheck, site, checkRule, and_assoc] using checkedSite
    obtain ⟨rfl, rfl, _⟩ := operands
    exact SliceL.ret adapters c checked e p run typing k s t s' before related decoded stepped

#print axioms proof
end Layout.Dscan.SliceL
