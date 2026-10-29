import SShape.Split.Control.PCOnly
import SShape.Split.Control.CoordinateFacts

/-! [inferred] Direct branches follow their actual destination. Calls record
both concrete continuation coordinates in the local LR-origin relation.
-- @ref LLP 0002.003#34-producers — transport direct control and saved return origins.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem branch_register (state : Arm64.State) (link : Bool) (off : Addr) (q : Fin 31) (different : q.val ≠ 30) :
    (Arm64.exec (.branch link off) state).x q = state.x q := by
  cases link with
  | false => rfl
  | true => exact SPromote.SummarySound.register_write_frame state 30 (state.pc+4) false q different

 theorem row_branch (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (heap : Heap run source target) (normal : Normal run index source target) (ordinary : ordinary index = true)
    (link : Bool) (off : Addr) (actual : Certificate.source index = .branch link off) :
    Boundary run (Word.exec (Certificate.source index) source) (Word.exec (Certificate.target (point index)) target) := by
  have chosen : Certificate.target (point index) = .branch link (displacement index off) := by
    rw [(ordinary_facts index normal.bound ordinary).2.2.2]
    simp only [Checker.relocated,actual]
  have shape : destinationShape index off = true := by
    have form := ordinary_form index normal.bound ordinary
    simpa only [instructionForm,actual] using form
  let next := (BitVec.ofNat 64 (4*index)+off).toNat/4
  have member : next ∈ realNext liveData.calls index := by
    rw [ordinary_next index ordinary,actual]
    cases link <;> exact List.mem_singleton_self _
  have map := ordinary_successor_coordinate index normal.bound ordinary next member
  have nextHeap : Heap run (Word.exec (Certificate.source index) source) (Word.exec (Certificate.target (point index)) target) := by
    apply no_stores_heap run source target heap _ _ (source_singleton run index source target heap normal)
      (ordinary_target_located run index source target heap normal ordinary)
      (by intro instruction member; cases List.mem_singleton.mp member; rw [actual]; rfl)
      (by intro instruction member; cases List.mem_singleton.mp member; rw [chosen]; rfl)
    rw [actual,chosen]
    cases link with
    | false => exact heap.link
    | true =>
      change ReturnOrigin run ((Arm64.exec (.branch true off) source.machine).x 30)
        ((Arm64.exec (.branch true (displacement index off)) target.machine).x 30)
      rw [STune.Split.Control.call_link,STune.Split.Control.call_link]
      refine Or.inr ⟨index,normal.bound,⟨off,actual⟩,?_,?_⟩
      · rw [normal.sourcePC]; bv_omega
      · rw [normal.target_point ordinary,(ordinary_facts index normal.bound ordinary).2.2.1]; bv_omega
  refine ⟨nextHeap,Or.inl ⟨next,successor_bound index normal.bound next member,
    successor_boundary index normal.bound normal.boundary next member,?_,?_,?_⟩⟩
  · rw [actual]
    change source.machine.pc+off = _
    rw [normal.sourcePC]
    exact source_destination run.a.imageBase index off shape
  · rw [chosen]
    change target.machine.pc+displacement index off = _
    rw [normal.target_point ordinary,map]
    exact relative_pc run.a.imageBase index off shape
  · have carried : ∀ q ∈ live next, q ∈ live index := by
      intro q used
      have key := live_key next (successor_bound index normal.bound next member) q used
      apply checked_carried index normal.bound next member q used
      rw [ordinary_effects index ordinary,actual]
      cases link <;> simp [STune.Checker.effects,SPromote.Static.effects,SPromote.Static.normalize] <;> omega
    rw [actual,chosen]
    constructor
    · intro q used
      have key := live_key next (successor_bound index normal.bound next member) q.val used
      have different : q.val ≠ 30 := by have := q.isLt; omega
      change (Arm64.exec (.branch link off) source.machine).x q = (Arm64.exec (.branch link (displacement index off)) target.machine).x q
      rw [branch_register source.machine link off q different,branch_register target.machine link _ q different]
      exact normal.data.1 q (carried q.val used)
    · intro used
      have left : (Arm64.exec (.branch link off) source.machine).flags = source.machine.flags := by cases link <;> rfl
      have right : (Arm64.exec (.branch link (displacement index off)) target.machine).flags = target.machine.flags := by cases link <;> rfl
      change (Arm64.exec _ source.machine).flags = (Arm64.exec _ target.machine).flags
      rw [left,right]
      exact normal.data.2 (carried 32 used)

end SShape.Split.Control
