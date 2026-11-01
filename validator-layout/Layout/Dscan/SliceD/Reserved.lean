import Layout.Dscan.Slices
import SDscan.Split.Line.WordGet
import SDscan.Split.Line.DemandChecks
import SDscan.Split.Line.ReservedChecks

/-! [observed] The final Line edit changes only 17 words. Reuse the checked
stage-3 reserved-instruction census everywhere else.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — reuse the exact decoded dscan image.
-/
namespace Layout.Dscan.SliceD
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 1000000
set_option maxHeartbeats 2000000

def reservedAt (index : Nat) : Bool :=
  match decode (SDscan.WordTransport.wordAt 4 index) with
  | some i => SDscan.Split.Line.scanReserved i
  | none => true

theorem changed_reserved : ([76] ++ List.range' 4360 16).all reservedAt = true := by
  decide +kernel

theorem old_getter (index : Nat) (bound : index < 4423) (i : Instr)
    (actual : oldWords[index]?.bind decode = some i) :
    decode (SDscan.WordTransport.wordAt 4 index) = some i := by
  have length : oldImage.words.length = 6105 := SDscan.word_count 4
  have inside : index < oldImage.words.length := by omega
  have getter := SDscan.Split.Line.word_getter 4 index (by omega)
  change oldImage.words[index]! = SDscan.WordTransport.wordAt 4 index at getter
  rw [←getter,getElem!_pos oldImage.words index inside]
  simpa only [oldWords,List.getElem?_toArray,List.getElem?_eq_getElem inside,Option.bind_some] using actual

theorem old_reserved (index : Nat) (bound : index < 4423) (i : Instr)
    (actual : oldWords[index]?.bind decode = some i) : ReservedInstruction i := by
  have decoded := old_getter index bound i actual
  by_cases changed : index = 76 ∨ (4360 ≤ index ∧ index < 4376)
  · have member : index ∈ [76] ++ List.range' 4360 16 := by
      simp only [List.mem_append,List.mem_singleton,List.mem_range'_1]
      omega
    have accepted := List.all_eq_true.mp changed_reserved index member
    simp only [reservedAt,decoded] at accepted
    exact SDscan.Split.Line.scan_reserved_sound i accepted
  · have unchanged : SDscan.changedAt 3 index = false := by
      exact decide_eq_false_iff_not.mpr changed
    have words := SDscan.WordTransport.unchanged 3 ⟨index/64,by omega⟩ ⟨index%64,by omega⟩
    have position : 64*(index/64)+index%64 = index := by omega
    simp only [position] at words
    have same : SDscan.WordTransport.wordAt 3 index = SDscan.WordTransport.wordAt 4 index := words unchanged
    rw [←same] at decoded
    have pin := (Bool.and_eq_true_iff.mp (SDscan.Split.Line.demand_checked index bound)).1
    have pinned : SDscan.Split.Line.codeAt index = decode (SDscan.WordTransport.wordAt 3 index) :=
      of_decide_eq_true pin
    exact SDscan.Split.Line.source_reserved index bound i (pinned.trans decoded)

#print axioms old_reserved
end Layout.Dscan.SliceD
