import SDscan.Split.HelperIdent.ScalarCode
import SPromote.CopyMachine

/-! [observed] Literal private save/reload blocks. [inferred] Their full word
views follow the existing generic sequential-copy semantics, avoiding concrete
heap expansion for each caller home.
-- @ref LLP 0002.003#34-producers — interpret actual copy blocks through checked word projections.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def helperPrologue : List (Copy 3238) := [
  .store 30 1120,.load 9 1048,.load 10 1049,.move 11 9]
def helperSaves : List (Copy 3238) := [
  .store 9 1048,.store 10 1049,.store 11 1050,.store 12 1051,.store 13 1052,
  .load 0 1053,.store 0 284,.load 0 1054,.store 0 285]
def helperReloads : List (Copy 3238) := [.load 9 1048,.load 10 1049,.load 11 1050,.load 13 286]
def callerAfter : List (Copy 3238) := [
  .load 9 1122,.load 10 1123,.load 14 1124,.load 11 1125,.load 15 1126,
  .load 19 1127,.load 20 1128,.load 21 1129,.load 22 1130,.load 23 1131,
  .load 24 1132,.load 25 1133,.load 26 1134,.load 27 1135,.load 28 1136,
  .load 12 1055,.move 13 12]

theorem prologue_code : helperPrologue.map Copy.instruction = sourceSlice 0 4 := by decide +kernel
theorem saves_code : helperSaves.map Copy.instruction = sourceSlice 26 9 := by decide +kernel
theorem reloads_code : helperReloads.map Copy.instruction = sourceSlice 38 4 := by decide +kernel
theorem caller_after_code : ∀ j : Fin 17,
    SShape.Certificate.target (2228+j.val) = (callerAfter.map Copy.instruction)[j.val]?.getD (.branch false 0) := by decide +kernel

 theorem saves_view (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64) :
    SPromote.WordView.view 3238 (s.x 6) (Lower.execList (sourceSlice 26 9) s) =
      SPromote.Transfer.execute (helperSaves.map Copy.pair) (SPromote.WordView.view 3238 (s.x 6) s) := by
  rw [←saves_code]
  exact execute_view (s.x 6) 3238 s helperSaves rfl nowrap (by decide +kernel)

 theorem reloads_view (frame : Addr) (s : Arm64.State) (base : s.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64) :
    SPromote.WordView.view 3238 frame (Lower.execList (sourceSlice 38 4) s) =
      SPromote.Transfer.execute (helperReloads.map Copy.pair) (SPromote.WordView.view 3238 frame s) := by
  rw [←reloads_code]
  exact execute_view frame 3238 s helperReloads base nowrap (by decide +kernel)

#print axioms saves_view
#print axioms reloads_view
end SDscan.Split.HelperIdent
