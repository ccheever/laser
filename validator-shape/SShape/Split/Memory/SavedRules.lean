import SShape.Split.Memory.MemoryRules

/-! [inferred] Saved LR slots carry relocated code pointers, never ordinary
byte equality. A restore uses the admitted source's actual initialized access.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve the real saved-link protocol without identifying private code payloads.
-/
namespace SShape.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem memory_link_form (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (form : Demand.sourceForm (.memory load size rt rn mode) = true) (link : rt.toNat = 30) :
    size = .x ∧ rn = 6 ∧ ∃ offset, mode = .offset offset ∧
      offset.toNat%8 = 0 ∧ offset.toNat+8 ≤ 25904 ∧ offset.toNat ∈ SClean.Links.proposal.links := by
  have same : rt = 30 := BitVec.eq_of_toNat_eq link
  subst rt
  unfold Demand.sourceForm at form
  split at form
  · simp_all
  · have actual := STune.Split.Memory.MetadataSound.target_memory load size 30 rn mode form
    exact False.elim (actual.2.2.1 rfl)

theorem saved_after (i : Nat) (bound : i < 4419) (outside : Demand.interior i = false) (normal : Demand.special i = false)
    (source target : Arm64.State) (shared : Shared i source target) (load : Bool) (offset : Addr)
    (shape : Certificate.source i = .memory load .x 30 6 (.offset offset)) :
    After i (Arm64.exec (.memory load .x 30 6 (.offset offset)) source)
      (Arm64.exec (.memory load .x 30 6 (.offset offset)) target) := by
  obtain ⟨summary,raw,uses,defs⟩ := memory_raw i bound outside normal load .x 30 6 (.offset offset) shape
  have noWriteback : SPromote.SummarySound.NoWriteback (.memory load .x 30 6 (.offset offset)) := trivial
  constructor
  · intro q member
    have notLink : q.val ≠ 30 := by
      intro same
      rcases List.mem_append.mp member with live | defined
      · rcases Demand.live_data i bound q.val live with physical | flags <;> omega
      · exact Demand.definitions_no_link i bound (by simpa only [same] using defined)
    have unwritten : q.val ∉ summary.definitions := by
      intro hit
      have equal := (memory_definitions load .x 30 6 (.offset offset) summary raw (by decide) q.val (by have := q.isLt; omega)).mp hit
      exact notLink equal.2
    rw [SPromote.SummarySound.register_frame _ summary raw noWriteback source q unwritten,
      SPromote.SummarySound.register_frame _ summary raw noWriteback target q unwritten]
    apply shared.1 q
    rcases List.mem_append.mp member with live | defined
    · exact live
    · exact False.elim (unwritten ((defs q.val (by have := q.isLt; omega) notLink).mp defined))
  · intro member
    have unwritten : 32 ∉ summary.definitions := by
      intro hit
      have equal := (memory_definitions load .x 30 6 (.offset offset) summary raw (by decide) 32 (by decide)).mp hit
      have impossible : (32 : Nat) ≠ 30 := by decide
      exact impossible equal.2
    have flags (state : Arm64.State) : (Arm64.exec (.memory load .x 30 6 (.offset offset)) state).flags = state.flags := by
      cases load with
      | false => rw [STune.Split.Memory.store_state state .x 30 6 (.offset offset) (by decide) trivial]
      | true =>
        rw [load_state state .x 30 6 (.offset offset) (by decide) trivial]
        exact write_flags state 30 (STune.Split.Memory.loadValue state .x 6 (.offset offset))
    rw [flags source,flags target]
    apply shared.2
    rcases List.mem_append.mp member with live | defined
    · exact live
    · exact False.elim (unwritten ((defs 32 (by decide) (by decide)).mp defined))

theorem saved_memory (run : Run) (head : List Instr) (word : Instr) (tail : List Instr)
    (split : run.instructions = head++word::tail) (i : Nat) (bound : i < 4419)
    (outside : Demand.interior i = false) (normal : Demand.special i = false)
    (target : FragmentV1Machine.State) (pair : Machine run i (Trace.stateAt run head) target)
    (load : Bool) (offset : Addr) (shape : Certificate.source i = .memory load .x 30 6 (.offset offset)) :
    Bytes.Related run.a (Word.exec (.memory load .x 30 6 (.offset offset)) (Trace.stateAt run head))
      (Word.exec (.memory load .x 30 6 (.offset offset)) target) ∧
    Links.Related run (Word.exec (.memory load .x 30 6 (.offset offset)) (Trace.stateAt run head))
      (Word.exec (.memory load .x 30 6 (.offset offset)) target) ∧
    After i (Arm64.exec (.memory load .x 30 6 (.offset offset)) (Trace.stateAt run head).machine)
      (Arm64.exec (.memory load .x 30 6 (.offset offset)) target.machine) := by
  have form := (Demand.ordinary i bound outside normal).1
  rw [shape] at form
  change decide (offset.toNat%8 = 0 ∧ offset.toNat+8 ≤ 25904 ∧ offset.toNat ∈ SClean.Links.proposal.links) = true at form
  obtain ⟨alignment,extent,links⟩ := of_decide_eq_true form
  let slot : Fin 3238 := ⟨offset.toNat/8,by omega⟩
  have scale : 8*slot.val = offset.toNat := by dsimp [slot]; omega
  have offsetEq : offset = BitVec.ofNat 64 (8*slot.val) := by rw [scale,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  have member : 8*slot.val ∈ SClean.Links.proposal.links := by rw [scale]; exact links
  have after := saved_after i bound outside normal _ _ pair.shared load offset shape
  refine ⟨?_,?_,after⟩
  · cases load with
    | false =>
      rw [offsetEq]
      exact Bytes.saved_store run _ target slot member pair.sourceBase pair.targetBase pair.bytes
    | true =>
      exact SPromote.MemoryFrame.pair_frame _ _ _ _ _ pair.bytes
        (SPromote.MemoryFrame.no_stores _ _ _ rfl) (SPromote.MemoryFrame.no_stores _ _ _ rfl)
  · cases load with
    | false =>
      rw [offsetEq]
      exact Links.save run _ target slot pair.sourceBase pair.targetBase pair.links
    | true =>
      have actual := (Trace.instruction run head word tail split i bound pair.sourcePC).trans shape
      have safe := Trace.safe run head word tail split
      rw [actual] at safe
      have access := safe ⟨true,(Trace.stateAt run head).machine.x 6+offset,8⟩
        (by simp [Lower.accesses,Arm64.address,Arm64.State.readX,Size.bytes])
      obtain ⟨_,region,_,_,_,_,initialized⟩ := access
      have first := initialized 0 (by change 0 < 8; decide)
      have init : (Trace.stateAt run head).initialized (run.a.frames+BitVec.ofNat 64 (8*slot.val)) = true := by
        simpa only [pair.sourceBase,offsetEq,BitVec.ofNat_eq_ofNat,BitVec.add_zero] using first
      rw [offsetEq]
      exact Links.restore run _ target slot pair.sourceBase pair.targetBase member init pair.links

end SShape.Split.Memory
