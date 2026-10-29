import SClean.Split.Memory.ReplayState
import SClean.ControlRows

/-!
[inferred] Replaying the same source path translates internal PCs and saved
links. The external host address remains the same on both executions.
-- @ref LLP 0002.003#34-producers — keep source relocation distinct from cleanup control correctness.
-/
namespace SClean.Split.Memory.Replay
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem host_not_code (run : Run) (index : Nat) (bound : index < 8985) :
    run.target.machine.x 30 ≠ BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*index) := by
  have gap := run.space.separate (Fresh.hostRegion (run.target.machine.x 30))
    (by simp [Fresh.forbidden])
  change run.base+2^33 ≤ (run.target.machine.x 30).toNat ∨
    (run.target.machine.x 30).toNat+1 ≤ run.base at gap
  intro same
  have numeric := congrArg BitVec.toNat same
  have baseValue := ReferenceEntry.base_value run.space
  rw [Lower.add_toNat _ (4*index) (by rw [baseValue]; have := run.space.bound; omega),baseValue] at numeric
  omega

theorem tagged_return (run : Run) (newBase : Addr) (left right : Addr)
    (tagged : Tagged (BitVec.ofNat 64 run.base) newBase (run.target.machine.x 30) left right)
    (next : Nat) (bound : next < 8985)
    (destination : left = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*next)) :
    right = newBase+BitVec.ofNat 64 (4*next) := by
  obtain ⟨tag,allowed,leftEq,rightEq⟩ := tagged
  by_cases zero : tag = 0
  · subst tag
    have host : left = run.target.machine.x 30 := leftEq
    exact False.elim (host_not_code run next bound (host.symm.trans destination))
  · simp only [ControlExecution.origin,zero,↓reduceIte] at leftEq rightEq
    have relative : BitVec.ofNat 64 (4*tag) = BitVec.ofNat 64 (4*next) := by
      rw [leftEq] at destination
      bv_omega
    rw [relative] at rightEq
    exact rightEq

theorem translated_relative (leftBase rightBase : Addr) (index next : Nat) (offset : Addr)
    (source target : Arm64.State)
    (sourcePC : source.pc = leftBase+BitVec.ofNat 64 (4*index))
    (targetPC : target.pc = rightBase+BitVec.ofNat 64 (4*index))
    (destination : source.pc+offset = leftBase+BitVec.ofNat 64 (4*next)) :
    target.pc+offset = rightBase+BitVec.ofNat 64 (4*next) := by
  rw [sourcePC] at destination
  rw [targetPC]
  bv_omega

theorem noncall_fields (instruction : Arm64.Instr) (control : ControlRows.NonCall instruction)
    (source : FragmentV1Machine.State) :
    (Word.exec instruction source).machine.x = source.machine.x ∧
    (Word.exec instruction source).machine.flags = source.machine.flags ∧
    (Word.exec instruction source).machine.sp = source.machine.sp ∧
    (Word.exec instruction source).machine.mem = source.machine.mem ∧
    (Word.exec instruction source).initialized = source.initialized := by
  have stores : Arm64.Conformance.stores instruction source.machine = [] := by
    cases control <;> rfl
  have initialized : (Word.exec instruction source).initialized = source.initialized := by
    funext address
    simp only [Word.exec,written,stores,List.any_nil,Bool.or_false]
  refine ⟨?_,?_,?_,?_,initialized⟩
  all_goals cases control <;> rfl

theorem noncall_related (a : EntryInput) (leftBase rightBase host : Addr) (index next : Nat)
    (source target : FragmentV1Machine.State)
    (related : Related a leftBase rightBase host index source target)
    (instruction : Arm64.Instr) (control : ControlRows.NonCall instruction)
    (sourcePC : (Word.exec instruction source).machine.pc = leftBase+BitVec.ofNat 64 (4*next))
    (targetPC : (Word.exec instruction target).machine.pc = rightBase+BitVec.ofNat 64 (4*next))
    (carry : ∀ r : Fin 31, ¬ignored next r.val → ¬ignored index r.val) :
    Related a leftBase rightBase host next (Word.exec instruction source) (Word.exec instruction target) := by
  have left := noncall_fields instruction control source
  have right := noncall_fields instruction control target
  refine ⟨sourcePC,targetPC,?_,?_,⟨?_,?_,?_⟩,?_,?_,?_,?_,?_⟩
  · rw [left.1]; exact related.sourceBase
  · rw [right.1]; exact related.targetBase
  · intro r tracked
    rw [left.1,right.1]
    exact related.registers.data r (carry r tracked)
  · rw [left.2.1,right.2.1]; exact related.registers.flags
  · rw [left.2.2.1,right.2.2.1]; exact related.registers.stack
  · intro address member
    rw [left.2.2.2.1,right.2.2.2.1]
    exact related.memory address member
  · intro address member
    rw [left.2.2.2.2,right.2.2.2.2]
    exact related.ghosts address member
  · rw [left.1,right.1]; exact related.link
  · intro offset member initialized
    rw [left.2.2.2.2] at initialized
    rw [left.2.2.2.1,right.2.2.2.1]
    exact related.words offset member initialized
  · intro byte bound
    rw [left.2.2.2.1,right.2.2.2.1]
    exact related.pool byte bound

#print axioms tagged_return
#print axioms noncall_related
end SClean.Split.Memory.Replay
