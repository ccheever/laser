import SDscan.Split.InlineIdent.Scalar.AtFollow
import SShape.Lookup

/-! [inferred] All scalar subpaths use one getter for the actual shaped words.
-- @ref LLP 0002.003#34-producers — pin small source regions and compose their physical paths.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

abbrev scalarGet := SShape.Certificate.target

theorem follows_congr (left right : Nat → Instr) (base : Addr) (indices : List Nat) (s : Arm64.State)
    (equal : ∀ index ∈ indices, left index = right index) :
    Follows left base indices s ↔ Follows right base indices s := by
  induction indices generalizing s with
  | nil => rfl
  | cons index rest ih =>
    simp only [Follows,SShape.Split.Control.machineFollows]
    rw [equal index (List.mem_cons_self ..)]
    exact and_congr_right fun _ => ih _ (fun i h => equal i (List.mem_cons_of_mem index h))

theorem scalar_get_inline (index : Nat) (lo : 3360 ≤ index) (hi : index < 3446) :
    scalarGet index = atScalar index := by
  have checked : ∀ offset : Fin 86, scalarGet (3360+offset.val) = atScalar (3360+offset.val) := by decide +kernel
  have position : 3360+(index-3360) = index := by omega
  simpa only [position] using checked ⟨index-3360,by omega⟩

theorem scalar_get_at (index : Nat) (lo : 1267 ≤ index) (hi : index < 1282) :
    scalarGet index = atScalarAt index := by
  have checked : ∀ offset : Fin 15, scalarGet (1267+offset.val) = atScalarAt (1267+offset.val) := by decide +kernel
  have position : 1267+(index-1267) = index := by omega
  simpa only [position] using checked ⟨index-1267,by omega⟩

theorem scalar_at_follows (base : Addr) (s : Arm64.State) (pc : s.pc = base+5068)
    (nowrap : (s.x 6).toNat+25904 ≤ 2^64)
    (active : s.mem.readLE (s.x 6+2224#64) 8 < s.mem.readLE (s.x 6+2280#64) 8) :
    Follows atScalarAt base ([1267]++scalarAtBodyIndices++[1278,1279,1280,1281]) s := by
  rw [follows_append,follows_append]
  have prologuePC : (Lower.execList scalarAtPrologue s).pc = base+5072 := by
    change s.pc+4 = base+5072
    rw [pc]
    bv_omega
  have afterActive : (Lower.execList scalarAtPrologue s).mem.readLE ((Lower.execList scalarAtPrologue s).x 6+2224#64) 8 <
      (Lower.execList scalarAtPrologue s).mem.readLE ((Lower.execList scalarAtPrologue s).x 6+2280#64) 8 := by
    rw [scalar_at_prologue_base]
    have index := scalar_at_prologue_word s 2224 nowrap (by decide +kernel)
    have limit := scalar_at_prologue_word s 2280 nowrap (by decide +kernel)
    rw [index,limit]
    exact active
  refine ⟨⟨⟨pc,trivial⟩,scalar_at_body_follows base _ prologuePC afterActive⟩,?_⟩
  have returnPC : (Lower.execList scalarAtBody (Lower.execList scalarAtPrologue s)).pc = base+5112 := by
    rw [scalar_at_body_pc _ afterActive,prologuePC]
    bv_omega
  change Follows atScalarAt base [1278,1279,1280,1281]
    (Lower.execList scalarAtBody (Lower.execList scalarAtPrologue s))
  generalize Lower.execList scalarAtBody (Lower.execList scalarAtPrologue s) = current at *
  change current.pc = base+5112 ∧ current.pc+4 = base+5116 ∧
    current.pc+4+4 = base+5120 ∧ current.pc+4+4+4 = base+5124 ∧ True
  rw [returnPC]
  refine ⟨rfl,by bv_omega,by bv_omega,by bv_omega,trivial⟩

#print axioms scalar_at_follows
end SDscan.Split.InlineIdent
