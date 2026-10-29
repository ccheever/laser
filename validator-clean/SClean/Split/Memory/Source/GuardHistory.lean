import SClean.Split.Memory.Source.SourceGuard
import SClean.ThresholdContinuation

/-!
[observed] Adapted source-only helper from the concurrent sc-clean-safety
lane (local worktree, 2026-10-28). [inferred] Independently checked here for
the memory proof; no other lane row or row proof is imported.

[inferred] A guard history records actual machine executions through the
comparison and address construction; it is stronger than a pool-shape check.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — propagate the semantic threshold bound.
-/
namespace SClean.Split.Memory.Source
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def guardBefore (index : Nat) : List Arm64.Instr :=
  (List.range (index-4986)).map (fun offset => Position.source (4986+offset))

def guardAddress (index : Nat) : List Arm64.Instr :=
  (List.range (index-4991)).map (fun offset => Position.source (4991+offset))

def guardResult (source : Arm64.State) : Arm64.State :=
  Arm64.exec (.compareBranch .x64 false 0 36) (Lower.execList (ThresholdGuard.code 9 309) source)

def GuardFallthrough (source : Arm64.State) : Prop :=
  (guardResult source).pc = (Lower.execList (ThresholdGuard.code 9 309) source).pc+4

def GuardHistory (index : Nat) (source : Arm64.State) : Prop :=
  (4987 ≤ index ∧ index ≤ 4990 → ∃ before, source = Lower.execList (guardBefore index) before) ∧
  (4991 ≤ index ∧ index ≤ 4996 → ∃ before, GuardFallthrough before ∧
    source = Lower.execList (guardAddress index) (guardResult before))

theorem guard_before_step (index : Nat) (lower : 4986 ≤ index) :
    guardBefore (index+1) = guardBefore index ++ [Position.source index] := by
  have next : index+1-4986 = (index-4986)+1 := by omega
  simp only [guardBefore,next,List.range_succ,List.map_append,List.map_singleton,
    show 4986+(index-4986) = index by omega]

theorem guard_address_step (index : Nat) (lower : 4991 ≤ index) :
    guardAddress (index+1) = guardAddress index ++ [Position.source index] := by
  have next : index+1-4991 = (index-4991)+1 := by omega
  simp only [guardAddress,next,List.range_succ,List.map_append,List.map_singleton,
    show 4991+(index-4991) = index by omega]

theorem guard_before_complete : guardBefore 4990 = ThresholdGuard.code 9 309 := by
  change [Position.source 4986,Position.source 4987,Position.source 4988,Position.source 4989] = _
  exact ThresholdGuard.source_prefix

theorem guard_address_complete : guardAddress 4996 = ThresholdContinuation.addressCode := rfl

theorem guard_history_initial (source : Arm64.State) : GuardHistory 0 source := by
  constructor <;> intro bound <;> omega

theorem guard_history_bound (source : Arm64.State) (history : GuardHistory 4996 source) :
    (source.x 9).toNat < 309 := by
  obtain ⟨before,fallthrough,equal⟩ := history.2 ⟨by decide,by decide⟩
  rw [equal,guard_address_complete]
  exact ThresholdContinuation.bound before fallthrough

theorem guard_history_step (run : Run) (source : FragmentV1Machine.State)
    (index next : Nat) (bound : index < 8985)
    (pc : source.machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*index))
    (nextPC : (Word.exec (Position.source index) source).machine.pc =
      BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*next))
    (link : SourceReturn (BitVec.ofNat 64 run.base) (run.target.machine.x 30) (source.machine.x 30))
    (history : GuardHistory index source.machine) :
    GuardHistory next (Word.exec (Position.source index) source).machine := by
  constructor
  · intro bounds
    have predecessor := guard_actual_predecessor run source index next bound bounds.1 (by omega) pc nextPC link
    subst next
    by_cases first : index = 4986
    · subst index
      exact ⟨source.machine,rfl⟩
    · obtain ⟨before,equal⟩ := history.1 ⟨by omega,by omega⟩
      refine ⟨before,?_⟩
      rw [guard_before_step index (by omega),Lower.execList_append]
      change Arm64.exec (Position.source index) source.machine =
        Arm64.exec (Position.source index) (Lower.execList (guardBefore index) before)
      rw [equal]
  · intro bounds
    have predecessor := guard_actual_predecessor run source index next bound (by omega) bounds.2 pc nextPC link
    subst next
    by_cases first : index = 4990
    · subst index
      obtain ⟨before,equal⟩ := history.1 ⟨by decide,by decide⟩
      rw [guard_before_complete] at equal
      refine ⟨before,?_,?_⟩
      · unfold GuardFallthrough guardResult
        rw [←equal,←ThresholdGuard.source_branch]
        change (Word.exec (Position.source 4990) source).machine.pc = source.machine.pc+4
        rw [nextPC,pc]
        bv_omega
      · change Arm64.exec (Position.source 4990) source.machine = guardResult before
        rw [equal,ThresholdGuard.source_branch]
        rfl
    · obtain ⟨before,fallthrough,equal⟩ := history.2 ⟨by omega,by omega⟩
      refine ⟨before,fallthrough,?_⟩
      rw [guard_address_step index (by omega),Lower.execList_append]
      change Arm64.exec (Position.source index) source.machine =
        Arm64.exec (Position.source index) (Lower.execList (guardAddress index) (guardResult before))
      rw [equal]

end SClean.Split.Memory.Source
