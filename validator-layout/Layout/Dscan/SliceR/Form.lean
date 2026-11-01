import Layout.Dscan.SliceR.Words

/-! [observed] Extract the address census at an arbitrary actual old word.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — connect bounded old decoding to the chunk certificate.
-/
namespace Layout.Dscan.SliceR
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

/- [inferred] Keep concrete image construction opaque while specializing the
symbolic getter; unfolding the generated image needlessly replays compilation. -/
attribute [local irreducible] SDscan.imageAt

theorem decode_getter (stage : Fin 5) (index : Nat) (bound : index < 4423) (i : Instr)
    (decoded : (SDscan.imageAt stage).words.toArray[index]?.bind decode = some i) :
    decode (SDscan.WordTransport.wordAt stage index) = some i := by
  have inside : index < (SDscan.imageAt stage).words.length := by
    rw [SDscan.word_count stage]
    omega
  have raw : decode (SDscan.imageAt stage).words[index] = some i := by
    rw [List.getElem?_toArray,List.getElem?_eq_getElem inside] at decoded
    exact decoded
  have pin := SDscan.Split.Line.word_getter stage index (by omega)
  rw [getElem!_pos (SDscan.imageAt stage).words index inside] at pin
  rw [←pin]
  exact raw

theorem address_form (index : Nat) (bound : index < 4423) (i : Instr)
    (decoded : oldWords[index]?.bind decode = some i) (kind : stepClass i = .address) :
    index = 2337 ∧ i = .adr false 1 14760 := by
  have chunk := List.all_eq_true.mp address_chunks (index/64) (List.mem_range.mpr (by omega))
  have cell := List.all_eq_true.mp chunk (index%64) (List.mem_range.mpr (by omega))
  have position : 64*(index/64)+index%64 = index := by omega
  rw [position] at cell
  have actual := decode_getter 4 index bound i decoded
  unfold addressWordCheck at cell
  rw [actual] at cell
  simp only [kind,ite_true,decide_eq_true_eq] at cell
  exact cell

#print axioms decode_getter
#print axioms address_form
end Layout.Dscan.SliceR
