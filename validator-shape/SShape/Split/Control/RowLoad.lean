import SShape.Split.Control.MemoryData
import SShape.Split.Control.Saved

/-! [inferred] Actual ordinary loads share bytes only after source-prefix
provenance establishes the read domain. Actual LR loads consume the initialized
saved-link origin relation instead of equating relocated code bytes.
-- @ref LLP 0002.003#34-producers — replay control-relevant loads independently of the other rows.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem row_load (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (heap : Heap run source target) (normal : Normal run index source target) (ordinary : ordinary index = true)
    (rest : List Instr) (history : History run (Certificate.source index::rest) source)
    (safe : ∀ event ∈ Lower.accesses (Certificate.source index) source.machine, AccessAllowed source event)
    (size : Arm64.Size) (rt rn : Fin 31) (mode : Address)
    (actual : Certificate.source index = .memory true size (Recipe.reg rt) (Recipe.reg rn) mode) :
    Boundary run (Word.exec (Certificate.source index) source) (Word.exec (Certificate.target (point index)) target) := by
  have form := memory_form index normal.bound ordinary true size _ _ mode actual
  have scalar := (STune.Split.Control.memory_registers true size _ _ mode form.1).1
  have addresses := memory_address_equal run index source target heap normal ordinary true size _ _ mode actual
  have chosen := memory_relocated index normal.bound ordinary true size _ _ mode actual
  have sourceLocated := source_singleton run index source target heap normal
  have targetLocated := ordinary_target_located run index source target heap normal ordinary
  rw [actual] at sourceLocated
  rw [chosen] at targetLocated
  have values : rt.val ≠ 30 →
      source.machine.mem.readLE (Arm64.address source.machine (Recipe.reg rn) mode).1 size.bytes =
        target.machine.mem.readLE (Arm64.address target.machine (Recipe.reg rn) mode).1 size.bytes := by
    intro notLink
    have sourceHistory : History run (.memory true size (Recipe.reg rt) (Recipe.reg rn) mode::rest) source := by
      simpa only [actual] using history
    have domain := history_read_domain run rest source size (Recipe.reg rt) (Recipe.reg rn) mode sourceHistory
      (by simpa only [Recipe.reg_toNat] using notLink)
    rw [←addresses]
    exact STune.Split.Control.read_bytes (readByte run.a) source target heap.bytes _ size.bytes domain
  have link : ReturnOrigin run
      ((Word.exec (.memory true size (Recipe.reg rt) (Recipe.reg rn) mode) source).machine.x 30)
      ((Word.exec (.memory true size (Recipe.reg rt) (Recipe.reg rn) mode) target).machine.x 30) := by
    by_cases saved : rt.val = 30
    · have register : rt = (30 : Fin 31) := Fin.ext saved
      subst rt
      have literal : Recipe.reg (30 : Fin 31) = (30 : Reg) := rfl
      rw [literal] at form actual ⊢
      obtain ⟨sizeEq,baseEq,off,modeEq,_aligned,_bound,member⟩ := saved_form true size (Recipe.reg rn) mode form.1
      subst size
      subst mode
      have baseValue : rn.val = 6 := by
        have numeric := congrArg BitVec.toNat baseEq
        simpa only [Recipe.reg_toNat,show (6 : Reg).toNat = 6 from rfl] using numeric
      have register : rn = (6 : Fin 31) := Fin.ext baseValue
      subst rn
      have reg : Recipe.reg (6 : Fin 31) = (6 : Reg) := rfl
      rw [reg] at actual ⊢
      have allowed := safe ⟨true,(Arm64.address source.machine 6 (.offset off)).1,8⟩ (by
        rw [actual]
        simp only [Lower.accesses,Arm64.Size.bytes,List.mem_singleton])
      obtain ⟨_nowrap,_region,_member,_regionNoWrap,_lower,_upper,initialized⟩ := allowed
      have first := initialized 0 (by change 0 < 8; omega)
      have address : (Arm64.address source.machine 6 (.offset off)).1+BitVec.ofNat 64 0 = run.a.frames+off := by
        change source.machine.readX 6 true+off+0 = _
        rw [show source.machine.readX 6 true = source.machine.x 6 from rfl,heap.sourceBase]
        bv_omega
      rw [address] at first
      exact saved_load_origin run source target heap off member first
    · change ReturnOrigin run ((Arm64.exec (.memory true size (Recipe.reg rt) (Recipe.reg rn) mode) source.machine).x 30) ((Arm64.exec (.memory true size (Recipe.reg rt) (Recipe.reg rn) mode) target.machine).x 30)
      rw [STune.Split.Control.memory_link source.machine true size rt rn mode form.2.1 scalar (fun _ => saved),
        STune.Split.Control.memory_link target.machine true size rt rn mode form.2.1 scalar (fun _ => saved)]
      exact heap.link
  have nextHeap : Heap run
      (Word.exec (.memory true size (Recipe.reg rt) (Recipe.reg rn) mode) source)
      (Word.exec (.memory true size (Recipe.reg rt) (Recipe.reg rn) mode) target) := by
    exact no_stores_heap run source target heap _ _ sourceLocated targetLocated
      (by intro instruction member; cases List.mem_singleton.mp member; rfl)
      (by intro instruction member; cases List.mem_singleton.mp member; rfl) link
  have data := load_data run index source target normal ordinary size rt rn mode form.2.1 scalar actual values
  have successor := memory_successor index normal.bound ordinary true size _ _ mode actual
  rw [actual,chosen]
  exact sequential_boundary run index source target _ _ normal ordinary nextHeap successor.2
    (ordinary_facts index normal.bound ordinary).2.2.1
    (Recipe.sequential_pc _ source.machine rfl) (Recipe.sequential_pc _ target.machine rfl) data

end SShape.Split.Control
