import SDscan.Split.Quote.CallGraph.Check0
import SDscan.Split.Quote.CallGraph.Check1
import SDscan.Split.Quote.CallGraph.Check2
import SDscan.Split.Quote.CallGraph.Check3
import SDscan.Split.Quote.CallGraph.Meaning

/-! [observed] Expose kernel-checked node bounds, LR forms and coverage.
-- @ref LLP 0002.003#34-producers — every real branch must have a checked successor or the canonical host return.
-/
namespace SDscan.Split.Quote.CallGraph
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

theorem count : nodeCount = 4026 := by decide +kernel
theorem initial_node : (node 0).index = 0 ∧ (node 0).before = some initial := by decide +kernel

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

theorem point_checked (id : Nat) (bound : id < nodeCount) : pointCheck id = true := by
  have size := count
  have chunk := checked ⟨id/64,by omega⟩
  have offsetBound : id%64 < min 64 (nodeCount-64*(id/64)) := by omega
  have cell := List.all_eq_true.mp chunk (id%64) (List.mem_range.mpr offsetBound)
  have restore : 64*(id/64)+id%64 = id := by omega
  simpa only [restore] using cell

theorem before_exists (id : Nat) (bound : id < nodeCount) :
    (node id).index < 4359 ∧ ∃ facts, (node id).before = some facts ∧ Bounded facts := by
  have checked := point_checked id bound
  unfold pointCheck at checked
  have parts := Bool.and_eq_true_iff.mp checked
  refine ⟨of_decide_eq_true parts.1,?_⟩
  cases actual : (node id).before with
  | none => simp only [actual] at parts; cases parts.2
  | some facts =>
    refine ⟨facts,rfl,?_⟩
    have homes := (Bool.and_eq_true_iff.mp (by simpa only [actual] using parts.2)).1
    intro offset tag member
    exact List.contains_iff_mem.mp (List.all_eq_true.mp homes (offset,tag) member)

theorem child_sound (parent : Node) (after : Abs) (index : Nat) (context : List Nat)
    (checked : child parent after index context = true) :
    ∃ id, id ∈ parent.next ∧ id < nodeCount ∧ (node id).index = index ∧ (node id).context = context ∧
      ∃ wanted, (node id).before = some wanted ∧ entails after wanted = true := by
  obtain ⟨id,_member,check⟩ := List.any_eq_true.mp checked
  have outer := Bool.and_eq_true_iff.mp check
  have middle := Bool.and_eq_true_iff.mp outer.1
  have inner := Bool.and_eq_true_iff.mp middle.1
  refine ⟨id,_member,of_decide_eq_true inner.1,beq_iff_eq.mp inner.2,beq_iff_eq.mp middle.2,?_⟩
  cases actual : (node id).before with
  | none => simp only [actual] at outer; cases outer.2
  | some wanted => exact ⟨wanted,rfl,by simpa only [actual] using outer.2⟩

end SDscan.Split.Quote.CallGraph
