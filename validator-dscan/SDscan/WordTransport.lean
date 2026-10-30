import SDscan.Image

/-! [observed] Chunk getters avoid repeatedly reducing a 6,105-word list.
-- @ref LLP 0002.003#34-producers — check the full complement of the exact changed ranges in the kernel.
-/
namespace SDscan.WordTransport
open Validator
set_option maxRecDepth 1000000
set_option Elab.async false
set_option maxHeartbeats 0

def wordAt (stage : Fin 5) (index : Nat) : BitVec 32 :=
  ((ImageData.chunks stage)[index/64]!).getD (index%64) 0

def unchangedCheck (cut : Fin 4) : Bool := (List.range 96).all fun chunk =>
  decide ((ImageData.chunks ⟨cut.val,by omega⟩)[chunk]! =
    (ImageData.chunks ⟨cut.val+1,by omega⟩)[chunk]!) ||
    (List.range 64).all fun offset => changedAt cut (64*chunk+offset) ||
      decide (wordAt ⟨cut.val,by omega⟩ (64*chunk+offset) =
        wordAt ⟨cut.val+1,by omega⟩ (64*chunk+offset))

theorem checked : ∀ cut : Fin 4, unchangedCheck cut = true := by decide +kernel

theorem unchanged : ∀ cut : Fin 4, ∀ chunk : Fin 96, ∀ offset : Fin 64,
    changedAt cut (64*chunk.val+offset.val) = false →
      wordAt ⟨cut.val,by omega⟩ (64*chunk.val+offset.val) =
      wordAt ⟨cut.val+1,by omega⟩ (64*chunk.val+offset.val) := by
  intro cut chunk offset same
  have row := List.all_eq_true.mp (checked cut) chunk.val (List.mem_range.mpr chunk.isLt)
  rcases Bool.or_eq_true_iff.mp row with block | cells
  · have equal := of_decide_eq_true block
    have div : (64*chunk.val+offset.val)/64 = chunk.val := by omega
    have mod : (64*chunk.val+offset.val)%64 = offset.val := by omega
    simp only [wordAt,div,mod,equal]
  · have cell := List.all_eq_true.mp cells offset.val (List.mem_range.mpr offset.isLt)
    simp only [same,Bool.false_or,decide_eq_true_eq] at cell
    exact cell

#print axioms unchanged
end SDscan.WordTransport
