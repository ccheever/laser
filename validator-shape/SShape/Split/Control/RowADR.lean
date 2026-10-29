import SShape.Split.Control.Sequential
import SShape.Split.Control.Address

/-! [inferred] Every retained ADR points to the unchanged literal pool.
-- @ref LLP 0002.003#34-producers — relate actual pool addresses after code relocation.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem ordinary_sequential_next (index : Nat) (bound : index < 4419) (ordinary : ordinary index = true)
    (sequential : Recipe.sequential (Certificate.source index) = true) :
    index+1 ∈ realNext liveData.calls index := by
  have checked := static_checked index bound
  simp only [staticCheck,Bool.and_eq_true] at checked
  have form := checked.1.1.2
  rw [ordinary] at form
  have following := (Bool.and_eq_true_iff.mp form).2
  have next := ordinary_next index ordinary
  generalize actual : Certificate.source index = instruction at sequential following next
  cases instruction <;> simp only [Recipe.sequential] at sequential <;> first | contradiction | skip
  all_goals
    have after : index+1 < 4419 := of_decide_eq_true following
    rw [next]
    simp [Checker.next,after]

 theorem row_adr (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (heap : Heap run source target) (normal : Normal run index source target) (ordinary : ordinary index = true)
    (rd : Reg) (off : Addr) (actual : Certificate.source index = .adr false rd off) :
    Boundary run (Word.exec (Certificate.source index) source) (Word.exec (Certificate.target (point index)) target) := by
  have chosen : Certificate.target (point index) = .adr false rd (displacement index off) := by
    rw [(ordinary_facts index normal.bound ordinary).2.2.2]
    simp only [Checker.relocated,actual]
  have shape : rd.toNat < 30 ∧ (BitVec.ofNat 64 (4*index)+off).toNat = 24108 := by
    have form := ordinary_form index normal.bound ordinary
    simpa only [instructionForm,actual,decide_eq_true_eq] using form
  have value : source.machine.pc+off = target.machine.pc+displacement index off := by
    rw [normal.sourcePC,normal.target_point ordinary,Sound.relative]
    simp only [bytePoint,shape.2,show ¬24108 < 17676 by omega,↓reduceIte]
    have round : BitVec.ofNat 64 (BitVec.ofNat 64 (4*index)+off).toNat = BitVec.ofNat 64 (4*index)+off := by
      rw [BitVec.ofNat_toNat,BitVec.setWidth_eq]
    rw [←shape.2,round]
    bv_omega
  have sequential : Recipe.sequential (Certificate.source index) = true := by rw [actual]; rfl
  have member := ordinary_sequential_next index normal.bound ordinary sequential
  have nextHeap : Heap run (Word.exec (Certificate.source index) source) (Word.exec (Certificate.target (point index)) target) := by
    apply no_stores_heap run source target heap _ _ (source_singleton run index source target heap normal)
      (ordinary_target_located run index source target heap normal ordinary)
      (by intro instruction member; cases List.mem_singleton.mp member; rw [actual]; rfl)
      (by intro instruction member; cases List.mem_singleton.mp member; rw [chosen]; rfl)
    rw [actual,chosen]
    change ReturnOrigin run ((Arm64.exec (.adr false rd off) source.machine).x 30)
      ((Arm64.exec (.adr false rd (displacement index off)) target.machine).x 30)
    rw [STune.Split.Control.adr_link _ rd off shape.1,STune.Split.Control.adr_link _ rd _ shape.1]
    exact heap.link
  have data : Agree (live (index+1)) (Word.exec (Certificate.source index) source).machine
      (Word.exec (Certificate.target (point index)) target).machine := by
    have effects : (actualEffects index).2 = (SPromote.Static.register rd).filter (· < 34) := by
      rw [ordinary_effects index ordinary,actual]
      simp only [STune.Checker.effects,SPromote.Static.effects,Option.map_some,Option.getD_some]
      simp [SPromote.Static.normalize,SPromote.Static.destination,SPromote.Static.register,
        show rd.toNat < 31 by omega,SPromote.Static.ordered,SPromote.Static.insert]
    rw [actual,chosen]
    constructor
    · intro q used
      by_cases equal : q.val = rd.toNat
      · change (source.machine.writeX rd (source.machine.pc+off)).x q = (target.machine.writeX rd (target.machine.pc+displacement index off)).x q
        simp [Arm64.State.writeX,show rd.toNat < 31 by omega,equal,value]
      · have prior := checked_carried index normal.bound (index+1) member q.val used (by
          rw [effects]
          intro written
          have inside := (List.mem_filter.mp written).1
          simp only [SPromote.Static.register,show rd.toNat < 31 by omega,↓reduceIte,List.mem_singleton] at inside
          exact equal inside)
        change (source.machine.writeX rd (source.machine.pc+off)).x q = (target.machine.writeX rd (target.machine.pc+displacement index off)).x q
        rw [SPromote.SummarySound.register_write_frame _ rd _ false q equal,
          SPromote.SummarySound.register_write_frame _ rd _ false q equal]
        exact normal.data.1 q prior
    · intro used
      have prior := checked_carried index normal.bound (index+1) member 32 used (by
        rw [effects]
        intro written
        have inside := (List.mem_filter.mp written).1
        have := register_key rd (by omega) 32 inside
        omega)
      change (source.machine.writeX rd (source.machine.pc+off)).flags = (target.machine.writeX rd (target.machine.pc+displacement index off)).flags
      simpa [Arm64.State.writeX,show rd.toNat < 31 by omega] using normal.data.2 prior
  apply sequential_boundary run index source target _ _ normal ordinary nextHeap member
    (ordinary_facts index normal.bound ordinary).2.2.1
    (by rw [actual]; exact Recipe.sequential_pc _ source.machine rfl)
    (by rw [chosen]; exact Recipe.sequential_pc _ target.machine rfl) data

end SShape.Split.Control
