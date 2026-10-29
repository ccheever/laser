import SClean.Split.Memory.Source.SourcePath
import SClean.Split.Memory.Source.GuardPredecessors

/-!
[observed] Adapted source-only helper from the concurrent sc-clean-safety
lane (local worktree, 2026-10-28). [inferred] Independently checked here for
the memory proof; no other lane row or row proof is imported.

[inferred] Source returns cannot enter the guard interior: host placement is
fresh, and no actual call in this window creates such a continuation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — carry actual guard provenance across a source path.
-/
namespace SClean.Split.Memory.Source
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source

theorem source_return_not_guard (run : Run) (value : Addr)
    (origin : SourceReturn (BitVec.ofNat 64 run.base) (run.target.machine.x 30) value)
    (next : Nat) (lower : 4987 ≤ next) (upper : next ≤ 4996) :
    value ≠ BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*next) := by
  intro same
  rcases origin with host | ⟨index,bound,⟨offset,call⟩,pointer⟩
  · have gap := run.space.separate (Fresh.hostRegion (run.target.machine.x 30)) (by simp [Fresh.forbidden])
    change run.base+2^33 ≤ (run.target.machine.x 30).toNat ∨
      (run.target.machine.x 30).toNat+1 ≤ run.base at gap
    rw [host] at same
    have numeric := congrArg BitVec.toNat same
    have baseValue := ReferenceEntry.base_value run.space
    have baseBound := run.space.bound
    rw [Lower.add_toNat _ (4*next) (by rw [baseValue]; omega),baseValue] at numeric
    omega
  · have bits : BitVec.ofNat 64 (4*(index+1)) = BitVec.ofNat 64 (4*next) := by
      rw [pointer] at same
      bv_omega
    have numeric := congrArg BitVec.toNat bits
    simp only [BitVec.toNat_ofNat] at numeric
    rw [Nat.mod_eq_of_lt (by omega),Nat.mod_eq_of_lt (by omega)] at numeric
    exact guard_not_call index (by omega) (by omega) offset call

theorem guard_relative_predecessor (base : Addr) (source : Arm64.State)
    (index next : Nat) (offset : Addr)
    (lower : 4987 ≤ next) (upper : next ≤ 4996)
    (pc : source.pc = base+BitVec.ofNat 64 (4*index))
    (nextPC : source.pc+offset = base+BitVec.ofNat 64 (4*next))
    (checked : guardDestination index offset = true) : index+1 = next := by
  have bits : BitVec.ofNat 64 (4*index)+offset = BitVec.ofNat 64 (4*next) := by
    rw [pc] at nextPC
    bv_omega
  have numeric : (BitVec.ofNat 64 (4*index)+offset).toNat = 4*next := by
    rw [bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)]
  change (if 4*4987 ≤ (BitVec.ofNat 64 (4*index)+offset).toNat ∧
      (BitVec.ofNat 64 (4*index)+offset).toNat ≤ 4*4996 then
    decide ((BitVec.ofNat 64 (4*index)+offset).toNat = 4*(index+1)) else true) = true at checked
  rw [numeric,if_pos (by omega)] at checked
  have equality := of_decide_eq_true checked
  omega

theorem guard_sequential_predecessor (base : Addr) (source : Arm64.State)
    (index next : Nat) (bound : index < 8985)
    (lower : 4987 ≤ next) (upper : next ≤ 4996)
    (pc : source.pc = base+BitVec.ofNat 64 (4*index))
    (nextPC : source.pc+4 = base+BitVec.ofNat 64 (4*next)) : index+1 = next := by
  have bits : BitVec.ofNat 64 (4*(index+1)) = BitVec.ofNat 64 (4*next) := by
    rw [pc] at nextPC
    rw [Nat.mul_add,BitVec.ofNat_add]
    change BitVec.ofNat 64 (4*index)+4 = BitVec.ofNat 64 (4*next)
    bv_omega
  have numeric := congrArg BitVec.toNat bits
  simp only [BitVec.toNat_ofNat] at numeric
  rw [Nat.mod_eq_of_lt (by omega),Nat.mod_eq_of_lt (by omega)] at numeric
  omega

def guardControl (index : Nat) (instruction : Arm64.Instr) : Bool :=
  match instruction with
  | .branch _ offset | .branchCond _ offset | .compareBranch _ _ _ offset | .testBranch _ _ _ offset =>
    guardDestination index offset
  | .branchReg register returned => decide (register = 30 ∧ returned = true)
  | instruction => Recipe.sequential instruction

theorem guard_instruction_predecessor (run : Run) (source : FragmentV1Machine.State)
    (instruction : Arm64.Instr) (index next : Nat) (bound : index < 8985)
    (lower : 4987 ≤ next) (upper : next ≤ 4996)
    (pc : source.machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*index))
    (nextPC : (Word.exec instruction source).machine.pc =
      BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*next))
    (link : SourceReturn (BitVec.ofNat 64 run.base) (run.target.machine.x 30) (source.machine.x 30))
    (checked : guardControl index instruction = true) : index+1 = next := by
  cases instruction with
  | branch takeLink offset =>
    change source.machine.pc+offset = _ at nextPC
    exact guard_relative_predecessor _ source.machine index next offset lower upper pc nextPC checked
  | branchCond condition offset =>
    simp only [Word.exec,Arm64.exec] at nextPC
    split at nextPC
    · exact guard_relative_predecessor _ source.machine index next offset lower upper pc nextPC checked
    · exact guard_sequential_predecessor _ source.machine index next bound lower upper pc nextPC
  | compareBranch width nonzero register offset =>
    simp only [Word.exec,Arm64.exec] at nextPC
    split at nextPC
    · exact guard_relative_predecessor _ source.machine index next offset lower upper pc nextPC checked
    · exact guard_sequential_predecessor _ source.machine index next bound lower upper pc nextPC
  | testBranch nonzero register bit offset =>
    simp only [Word.exec,Arm64.exec] at nextPC
    split at nextPC
    · exact guard_relative_predecessor _ source.machine index next offset lower upper pc nextPC checked
    · exact guard_sequential_predecessor _ source.machine index next bound lower upper pc nextPC
  | branchReg register returned =>
    have parts : register = 30 ∧ returned = true := of_decide_eq_true checked
    obtain ⟨rfl,rfl⟩ := parts
    have returned : source.machine.x 30 = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*next) := by
      change source.machine.x 30 = _ at nextPC
      exact nextPC
    exact False.elim (source_return_not_guard run _ link next lower upper returned)
  | _ =>
    dsimp only [Word.exec] at nextPC
    simp only [guardControl] at checked
    rw [Recipe.sequential_pc _ _ checked] at nextPC
    exact guard_sequential_predecessor _ source.machine index next bound lower upper pc nextPC

theorem guard_actual_predecessor (run : Run) (source : FragmentV1Machine.State)
    (index next : Nat) (bound : index < 8985)
    (lower : 4987 ≤ next) (upper : next ≤ 4996)
    (pc : source.machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*index))
    (nextPC : (Word.exec (Position.source index) source).machine.pc =
      BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*next))
    (link : SourceReturn (BitVec.ofNat 64 run.base) (run.target.machine.x 30) (source.machine.x 30)) :
    index+1 = next := by
  apply guard_instruction_predecessor run source (Position.source index) index next bound lower upper pc nextPC link
  exact guard_predecessor_row index bound

end SClean.Split.Memory.Source
