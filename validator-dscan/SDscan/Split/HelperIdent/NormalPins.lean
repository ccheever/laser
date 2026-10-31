import SDscan.Split.HelperIdent.LocalLookup
import SDscan.Split.HelperIdent.ContextChecks

/-! [observed] Every reached ordinary contextual position has exactly its
scalar instruction in the helper-only image. [inferred] Reached helper bodies
are consumed by the explicit macro, rather than replayed as ordinary words.
-- @ref LLP 0002.003#34-producers — pin the entire unchanged contextual complement.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

 theorem small_unchanged : ∀ j : Fin 128, changedAt 0 (1792+j.val) = false →
    Lookup.codeAt (1792+j.val) = Typing.instruction (1792+j.val) := by decide +kernel

 theorem code_unchanged (index : Nat) (bound : index < 4359) (same : changedAt 0 index = false) :
    Lookup.codeAt index = Typing.instruction index := by
  by_cases special : index/64 = 28 ∨ index/64 = 29
  · have lower : 1792 ≤ index := by omega
    have upper : index < 1920 := by omega
    have j : index = 1792+(index-1792) := by omega
    rw [j]
    exact small_unchanged ⟨index-1792,by omega⟩ (by rw [←j]; exact same)
  · have chunkBound : index/64 < 69 := by omega
    have n28 : index/64 ≠ 28 := fun eq => special (Or.inl eq)
    have n29 : index/64 ≠ 29 := fun eq => special (Or.inr eq)
    have unchanged := (unchanged_chunks ⟨index/64,chunkBound⟩ n28 n29).2
    have sourceBound : index/64 < SShape.bundle.code.size := by rw [SShape.Lookup.block_count]; exact chunkBound
    have targetBound : index/64 < codeChunks.size := by rw [Lookup.block_count]; exact chunkBound
    unfold Lookup.codeAt Typing.instruction SShape.Certificate.target
    simp only [Array.getElem?_eq_getElem sourceBound,Array.getElem?_eq_getElem targetBound,Option.getD_some]
    rw [unchanged]

 theorem helper_unreachable : ∀ j : Fin 43, (Contextual.row (1832+j.val)).reachable = false := by decide +kernel

 theorem normal_literal (index : Nat) (bound : index < 4359) (reached : (Contextual.row index).reachable = true) :
    localImage.intentions[index]? = some (Typing.instruction index) := by
  rw [Lookup.target index bound]
  congr 1
  apply code_unchanged index bound
  by_cases body : 1832 ≤ index ∧ index < 1875
  · have dead := helper_unreachable ⟨index-1832,by omega⟩
    have same : 1832+(index-1832) = index := by omega
    rw [same,reached] at dead
    contradiction
  · simp [changedAt,body]

#print axioms normal_literal
end SDscan.Split.HelperIdent
