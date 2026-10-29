import SShape.Split.Control.StoreHeap

/-! [inferred] All actual ordinary stores preserve the local control heap.
Source-prefix provenance discharges the indirect saved-link exclusion.
-- @ref LLP 0002.003#34-producers — replay actual stores and their code-origin payloads.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem row_store (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (heap : Heap run source target) (normal : Normal run index source target) (ordinary : ordinary index = true)
    (rest : List Instr) (history : History run (Certificate.source index::rest) source)
    (size : Arm64.Size) (rt rn : Fin 31) (mode : Address)
    (actual : Certificate.source index = .memory false size (Recipe.reg rt) (Recipe.reg rn) mode) :
    Boundary run (Word.exec (Certificate.source index) source) (Word.exec (Certificate.target (point index)) target) := by
  have form := memory_form index normal.bound ordinary false size _ _ mode actual
  have scalar := (STune.Split.Control.memory_registers false size _ _ mode form.1).1
  have addresses := memory_address_equal run index source target heap normal ordinary false size _ _ mode actual
  have chosen := memory_relocated index normal.bound ordinary false size _ _ mode actual
  have sourceLocated := source_singleton run index source target heap normal
  have targetLocated := ordinary_target_located run index source target heap normal ordinary
  rw [actual] at sourceLocated
  rw [chosen] at targetLocated
  have nextHeap : Heap run
      (Word.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) source)
      (Word.exec (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) target) := by
    by_cases saved : rt.val = 30
    · have register : rt = (30 : Fin 31) := Fin.ext saved
      subst rt
      have literal : Recipe.reg (30 : Fin 31) = (30 : Reg) := rfl
      rw [literal] at form sourceLocated targetLocated ⊢
      obtain ⟨sizeEq,baseEq,off,modeEq,alignment,bound,member⟩ := saved_form false size (Recipe.reg rn) mode form.1
      subst size
      subst mode
      have baseValue : rn.val = 6 := by
        have numeric := congrArg BitVec.toNat baseEq
        simpa only [Recipe.reg_toNat,show (6 : Reg).toNat = 6 from rfl] using numeric
      have register : rn = (6 : Fin 31) := Fin.ext baseValue
      subst rn
      have reg : Recipe.reg (6 : Fin 31) = (6 : Reg) := rfl
      rw [reg] at sourceLocated targetLocated ⊢
      exact saved_store_heap run source target heap off alignment bound member sourceLocated targetLocated
    · have sourceHistory : History run (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode::rest) source := by
        simpa only [actual] using history
      have outside := history_store_outside run rest source size (Recipe.reg rt) (Recipe.reg rn) mode sourceHistory
        (by simpa only [Recipe.reg_toNat] using saved)
      have rtBound : rt.val < 30 := by have := rt.isLt; omega
      have values := memory_payload_equal run index source target normal ordinary size rt rn mode rtBound actual
      exact ordinary_store_heap run source target heap size rt rn mode form.2.1 scalar sourceLocated targetLocated addresses values outside
  have data := store_data run index source target normal ordinary size rt rn mode form.2.1 scalar actual
  have successor := memory_successor index normal.bound ordinary false size _ _ mode actual
  rw [actual,chosen]
  exact sequential_boundary run index source target _ _ normal ordinary nextHeap successor.2
    (ordinary_facts index normal.bound ordinary).2.2.1
    (Recipe.sequential_pc _ source.machine rfl) (Recipe.sequential_pc _ target.machine rfl) data

end SShape.Split.Control
