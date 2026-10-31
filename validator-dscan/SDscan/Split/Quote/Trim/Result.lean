import SDscan.Split.Quote.Trim.GlobalStep
import SDscan.Split.Quote.RootEnd.PublicScope

/-! [inferred] The initialized trim result supplies the real root reload;
the source completion itself supplies the load's initialization permission.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — close the numeric end invariant before permitting wide quote loads.
-/
namespace SDscan.Split.Quote.Trim
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem result_home (run : Run 2) (flow : SourceFlowInvariant run) (nStores : SourceN.StoreInvariant run)
    (stores : HomeStoreInvariant run numericHomes) (state : FragmentV1Machine.State) (reached : SourceReachable run state) :
    BoundHome run 0x450 state := by
  apply produced_home run flow stores 0x450 1248 (by simp [numericHomes]) (by decide) (by decide) 11 unique_result ?_ ?_ state reached
  · decide +kernel
  · exact result_payload run flow nStores stores

theorem trim_result (run : Run 2) (flow : SourceFlowInvariant run) (nStores : SourceN.StoreInvariant run)
    (stores : HomeStoreInvariant run numericHomes) : RootEnd.TrimResultInvariant run := by
  intro state reached pc
  have safe := reached_word_safe run state reached 128 (by decide) pc
  rw [code128] at safe
  have bound := BoundHome.load run 0x450 state (reached.frame run state) 15 (result_home run flow nStores stores state reached) safe
  have loaded := RootEnd.loaded_15 run state (reached.frame run state) 0x450
  have normalized : ((Word.exec (.memory true .x 15 6 (.offset 0x450)) state).machine.x 15).toNat ≤ run.a.n := by
    simpa only [BitVec.ofNat_eq_ofNat,show Recipe.reg (15 : Fin 31) = (15 : Reg) from rfl] using bound
  rw [loaded] at normalized
  exact normalized

#print axioms result_home
#print axioms trim_result
end SDscan.Split.Quote.Trim
