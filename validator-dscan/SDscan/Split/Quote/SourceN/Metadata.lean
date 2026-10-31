import SDscan.Split.Quote.SourceN.Check0
import SDscan.Split.Quote.SourceN.Check1
import SDscan.Split.Quote.SourceN.Check2
import SDscan.Split.Quote.SourceN.Check3
import SDscan.Split.Quote.SourceEdge

/-! [observed] Interpret checked root-length register and home definitions.
-- @ref LLP 0002.003#34-producers — expose only finite certificate consequences.
-/
namespace SDscan.Split.Quote.SourceN
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
theorem checked_0 (i : Nat) (lo : 0 ≤ i) (hi : i < 18) : checkChunk i = true := by
  have options : i = 0 ∨ i = 1 ∨ i = 2 ∨ i = 3 ∨ i = 4 ∨ i = 5 ∨ i = 6 ∨ i = 7 ∨ i = 8 ∨ i = 9 ∨ i = 10 ∨ i = 11 ∨ i = 12 ∨ i = 13 ∨ i = 14 ∨ i = 15 ∨ i = 16 ∨ i = 17 := by omega
  rcases options with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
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
  · exact chunk_16
  · exact chunk_17

theorem checked_1 (i : Nat) (lo : 18 ≤ i) (hi : i < 36) : checkChunk i = true := by
  have options : i = 18 ∨ i = 19 ∨ i = 20 ∨ i = 21 ∨ i = 22 ∨ i = 23 ∨ i = 24 ∨ i = 25 ∨ i = 26 ∨ i = 27 ∨ i = 28 ∨ i = 29 ∨ i = 30 ∨ i = 31 ∨ i = 32 ∨ i = 33 ∨ i = 34 ∨ i = 35 := by omega
  rcases options with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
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
  · exact chunk_32
  · exact chunk_33
  · exact chunk_34
  · exact chunk_35

theorem checked_2 (i : Nat) (lo : 36 ≤ i) (hi : i < 54) : checkChunk i = true := by
  have options : i = 36 ∨ i = 37 ∨ i = 38 ∨ i = 39 ∨ i = 40 ∨ i = 41 ∨ i = 42 ∨ i = 43 ∨ i = 44 ∨ i = 45 ∨ i = 46 ∨ i = 47 ∨ i = 48 ∨ i = 49 ∨ i = 50 ∨ i = 51 ∨ i = 52 ∨ i = 53 := by omega
  rcases options with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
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
  · exact chunk_48
  · exact chunk_49
  · exact chunk_50
  · exact chunk_51
  · exact chunk_52
  · exact chunk_53

theorem checked_3 (i : Nat) (lo : 54 ≤ i) (hi : i < 69) : checkChunk i = true := by
  have options : i = 54 ∨ i = 55 ∨ i = 56 ∨ i = 57 ∨ i = 58 ∨ i = 59 ∨ i = 60 ∨ i = 61 ∨ i = 62 ∨ i = 63 ∨ i = 64 ∨ i = 65 ∨ i = 66 ∨ i = 67 ∨ i = 68 := by omega
  rcases options with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact chunk_54
  · exact chunk_55
  · exact chunk_56
  · exact chunk_57
  · exact chunk_58
  · exact chunk_59
  · exact chunk_60
  · exact chunk_61
  · exact chunk_62
  · exact chunk_63
  · exact chunk_64
  · exact chunk_65
  · exact chunk_66
  · exact chunk_67
  · exact chunk_68

theorem checked (chunk : Fin 69) : checkChunk chunk.val = true := by
  by_cases a : chunk.val < 18
  · exact checked_0 chunk.val (by omega) a
  by_cases b : chunk.val < 36
  · exact checked_1 chunk.val (by omega) b
  by_cases c : chunk.val < 54
  · exact checked_2 chunk.val (by omega) c
  exact checked_3 chunk.val (by omega) chunk.isLt

theorem point_checked (i : Nat) (bound : i < 4359) : pointCheck i = true := by
  have chunk := checked ⟨i/64,by omega⟩
  have offsetBound : i%64 < min 64 (4359-64*(i/64)) := by omega
  have cell := List.all_eq_true.mp chunk (i%64) (List.mem_range.mpr offsetBound)
  have restore : 64*(i/64)+i%64 = i := by omega
  simpa only [restore] using cell

theorem active_point (i : Nat) (bound : i < 4359) (present : active i = true) :
    (Dead.next i).all (fun j => active j && edge i j) = true ∧ storeCheck i = true := by
  have checked := point_checked i bound
  rw [pointCheck,present] at checked
  exact Bool.and_eq_true_iff.mp (by simpa only [Bool.not_true,Bool.false_or] using checked)

theorem edge_checked (i j : Nat) (bound : i < 4359) (present : active i = true) (member : j ∈ Dead.next i) : active j = true ∧ edge i j = true :=
  Bool.and_eq_true_iff.mp (List.all_eq_true.mp (active_point i bound present).1 j member)

theorem initial_active : active 0 = true := by decide +kernel
theorem initial9 : known9 0 = false := by decide +kernel
theorem root9 : known9 70 = true ∧ known9 76 = true ∧ known9 77 = true := by decide +kernel

theorem predecessor9 (i j : Nat) (bound : i < 4359) (present : active i = true) (member : j ∈ Dead.next i) (wanted : known9 j = true) :
    Dead.code i = .memory true .x 9 6 (.offset 0x4a00) ∨ (known9 i = true ∧ preserves9 (Dead.code i) = true) := by
  have parts := (Bool.and_eq_true_iff.mp (edge_checked i j bound present member).2).2
  rw [wanted] at parts
  simpa only [Bool.not_true,Bool.false_or,Bool.or_eq_true,decide_eq_true_eq,Bool.and_eq_true] using parts

theorem predecessor1 (i j : Nat) (bound : i < 4359) (present : active i = true) (member : j ∈ Dead.next i) (wanted : entryRegion j = true) : i = 0 ∧ j = 1 := by
  have parts := (Bool.and_eq_true_iff.mp (edge_checked i j bound present member).2).1
  rw [wanted] at parts
  simpa only [Bool.not_true,Bool.false_or,decide_eq_true_eq] using parts

theorem direct_form (i : Nat) (bound : i < 4359) (present : active i = true) (size : Size) (rt : Reg) (off : Addr)
    (actual : Dead.code i = .memory false size rt 6 (.offset off)) :
    size = .x ∧ off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904 ∧
      (off = 0x4a00 → (i = 1 ∧ rt = 1) ∨ (rt = 9 ∧ known9 i = true)) := by
  have checked := (active_point i bound present).2
  rw [storeCheck,actual] at checked
  have parts := Bool.and_eq_true_iff.mp (by simpa only [show ((6 : Reg) == 6) = true from rfl,ite_true] using checked)
  obtain ⟨rfl,alignment,extent⟩ := of_decide_eq_true parts.1
  refine ⟨rfl,alignment,extent,?_⟩
  intro same
  simpa [same,Bool.or_eq_true,Bool.and_eq_true,beq_iff_eq] using parts.2

end SDscan.Split.Quote.SourceN
