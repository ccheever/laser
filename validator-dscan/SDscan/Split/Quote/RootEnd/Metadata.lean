import SDscan.Split.Quote.RootEnd.Check0
import SDscan.Split.Quote.RootEnd.Check1
import SDscan.Split.Quote.RootEnd.Check2
import SDscan.Split.Quote.RootEnd.Check3
import SDscan.Split.Quote.RootEnd.Step

/-! [observed] Expose checked numeric demand and interpret weakening.
-- @ref LLP 0002.003#34-producers — the root's live end is demanded at word 704.
-/
namespace SDscan.Split.Quote.RootEnd
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
theorem checked_0 (i : Nat) (lo : 0 ≤ i) (hi : i < 16) : checkChunk i = true := by
  have options : i = 0 ∨ i = 1 ∨ i = 2 ∨ i = 3 ∨ i = 4 ∨ i = 5 ∨ i = 6 ∨ i = 7 ∨ i = 8 ∨ i = 9 ∨ i = 10 ∨ i = 11 ∨ i = 12 ∨ i = 13 ∨ i = 14 ∨ i = 15 := by omega
  rcases options with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact chunk_0
  · exact chunk_1
  · exact chunk_2
  · exact chunk_3
  · exact chunk_4
  · exact chunk_5
  · exact chunk_6
  · exact chunk_7
  · exact chunk_8
  · exact chunk_9
  · exact chunk_10
  · exact chunk_11
  · exact chunk_12
  · exact chunk_13
  · exact chunk_14
  · exact chunk_15

theorem checked_1 (i : Nat) (lo : 16 ≤ i) (hi : i < 32) : checkChunk i = true := by
  have options : i = 16 ∨ i = 17 ∨ i = 18 ∨ i = 19 ∨ i = 20 ∨ i = 21 ∨ i = 22 ∨ i = 23 ∨ i = 24 ∨ i = 25 ∨ i = 26 ∨ i = 27 ∨ i = 28 ∨ i = 29 ∨ i = 30 ∨ i = 31 := by omega
  rcases options with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact chunk_16
  · exact chunk_17
  · exact chunk_18
  · exact chunk_19
  · exact chunk_20
  · exact chunk_21
  · exact chunk_22
  · exact chunk_23
  · exact chunk_24
  · exact chunk_25
  · exact chunk_26
  · exact chunk_27
  · exact chunk_28
  · exact chunk_29
  · exact chunk_30
  · exact chunk_31

theorem checked_2 (i : Nat) (lo : 32 ≤ i) (hi : i < 48) : checkChunk i = true := by
  have options : i = 32 ∨ i = 33 ∨ i = 34 ∨ i = 35 ∨ i = 36 ∨ i = 37 ∨ i = 38 ∨ i = 39 ∨ i = 40 ∨ i = 41 ∨ i = 42 ∨ i = 43 ∨ i = 44 ∨ i = 45 ∨ i = 46 ∨ i = 47 := by omega
  rcases options with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact chunk_32
  · exact chunk_33
  · exact chunk_34
  · exact chunk_35
  · exact chunk_36
  · exact chunk_37
  · exact chunk_38
  · exact chunk_39
  · exact chunk_40
  · exact chunk_41
  · exact chunk_42
  · exact chunk_43
  · exact chunk_44
  · exact chunk_45
  · exact chunk_46
  · exact chunk_47

theorem checked_3 (i : Nat) (lo : 48 ≤ i) (hi : i < 63) : checkChunk i = true := by
  have options : i = 48 ∨ i = 49 ∨ i = 50 ∨ i = 51 ∨ i = 52 ∨ i = 53 ∨ i = 54 ∨ i = 55 ∨ i = 56 ∨ i = 57 ∨ i = 58 ∨ i = 59 ∨ i = 60 ∨ i = 61 ∨ i = 62 := by omega
  rcases options with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact chunk_48
  · exact chunk_49
  · exact chunk_50
  · exact chunk_51
  · exact chunk_52
  · exact chunk_53
  · exact chunk_54
  · exact chunk_55
  · exact chunk_56
  · exact chunk_57
  · exact chunk_58
  · exact chunk_59
  · exact chunk_60
  · exact chunk_61
  · exact chunk_62

theorem checked (chunk : Fin 63) : checkChunk chunk.val = true := by
  by_cases a : chunk.val < 16
  · exact checked_0 chunk.val (by omega) a
  by_cases b : chunk.val < 32
  · exact checked_1 chunk.val (by omega) b
  by_cases c : chunk.val < 48
  · exact checked_2 chunk.val (by omega) c
  exact checked_3 chunk.val (by omega) chunk.isLt

theorem point_checked (id : Nat) (bound : id < CallGraph.nodeCount) : pointCheck id = true := by
  have size := CallGraph.count
  have chunk := checked ⟨id/64,by omega⟩
  have offsetBound : id%64 < min 64 (CallGraph.nodeCount-64*(id/64)) := by omega
  have cell := List.all_eq_true.mp chunk (id%64) (List.mem_range.mpr offsetBound)
  have restore : 64*(id/64)+id%64 = id := by omega
  simpa only [restore] using cell

theorem initial_facts : facts 0 = some ⟨false,false⟩ := by decide +kernel

theorem child_facts (id child : Nat) (bound : id < CallGraph.nodeCount) (member : child ∈ (CallGraph.node id).next)
    (before : Facts) (known : facts id = some before) :
    ∃ wanted, facts child = some wanted ∧ entails (transfer (CallGraph.node id).index before) wanted = true := by
  have checked := point_checked id bound
  rw [pointCheck,known] at checked
  have cell := List.all_eq_true.mp (Bool.and_eq_true_iff.mp checked).1 child member
  cases actual : facts child with
  | none => simp only [actual] at cell; contradiction
  | some wanted => exact ⟨wanted,rfl,by simpa only [actual] using cell⟩

theorem wanted_root (id : Nat) (bound : id < CallGraph.nodeCount) (before : Facts)
    (known : facts id = some before) (index : (CallGraph.node id).index = 704) : before.register = true := by
  have checked := point_checked id bound
  rw [pointCheck,known] at checked
  have wanted := (Bool.and_eq_true_iff.mp checked).2
  simpa only [index,show ((704 : Nat) != 704) = false from rfl,Bool.false_or] using wanted

theorem entails_sound (run : Run 2) (after wanted : Facts) (state : FragmentV1Machine.State)
    (checked : entails after wanted = true) (before : Meaning run after state) : Meaning run wanted state := by
  have parts := Bool.and_eq_true_iff.mp checked
  refine ⟨?_,?_⟩
  · intro wanted
    apply before.1
    simpa only [entails,wanted,Bool.not_true,Bool.false_or] using parts.1
  · intro wanted
    apply before.2
    simpa only [entails,wanted,Bool.not_true,Bool.false_or] using parts.2

end SDscan.Split.Quote.RootEnd
