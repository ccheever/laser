import SClean.Split.Safety.TwinRelation

/-!
[inferred] The two promoted images have identical relative instructions.
Their control coordinates differ only by the two bases, except on the shared
host return. These lemmas concern source/source relocation only.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve actual source coordinates while recovering read provenance.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem reference_host_excluded (run : Run) (index : Nat) (bound : index < 8985) :
    run.target.machine.x 30 ≠ BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*index) := by
  have gap := run.space.separate (Fresh.hostRegion (run.target.machine.x 30)) (by simp [Fresh.forbidden])
  change run.base+2^33 ≤ (run.target.machine.x 30).toNat ∨ (run.target.machine.x 30).toNat+1 ≤ run.base at gap
  intro same
  have numeric := congrArg BitVec.toNat same
  have baseValue := ReferenceEntry.base_value run.space
  have baseBound := run.space.bound
  rw [Lower.add_toNat _ (4*index) (by rw [baseValue]; omega),baseValue] at numeric
  omega

theorem source_relative_index (base : Addr) (source : Arm64.State)
    (index next : Nat) (offset : Addr) (nextBound : next < 8985)
    (pc : source.pc = base+BitVec.ofNat 64 (4*index))
    (nextPC : source.pc+offset = base+BitVec.ofNat 64 (4*next)) :
    (BitVec.ofNat 64 (4*index)+offset).toNat/4 = next := by
  have bits : BitVec.ofNat 64 (4*index)+offset = BitVec.ofNat 64 (4*next) := by
    rw [pc] at nextPC
    bv_omega
  rw [bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)]
  omega

theorem source_sequential_index (base : Addr) (source : Arm64.State)
    (index next : Nat) (indexBound : index < 8985) (nextBound : next < 8985)
    (pc : source.pc = base+BitVec.ofNat 64 (4*index))
    (nextPC : source.pc+4 = base+BitVec.ofNat 64 (4*next)) : next = index+1 := by
  have indexValue := source_relative_index base source index next 4 nextBound pc nextPC
  have bits : BitVec.ofNat 64 (4*index)+(4 : Addr) = BitVec.ofNat 64 (4*(index+1)) := by
    rw [Nat.mul_add,BitVec.ofNat_add]
    rfl
  rw [bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)] at indexValue
  omega

theorem twin_relative_pc (run : Run) (source other : Arm64.State) (index next : Nat) (offset : Addr)
    (sourcePC : source.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*index))
    (otherPC : other.pc = BitVec.ofNat 64 (shadowBase run)+BitVec.ofNat 64 (4*index))
    (nextPC : source.pc+offset = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*next)) :
    other.pc+offset = BitVec.ofNat 64 (shadowBase run)+BitVec.ofNat 64 (4*next) := by
  rw [sourcePC] at nextPC
  rw [otherPC]
  bv_omega

theorem twin_sequential_pc (run : Run) (source other : FragmentV1Machine.State)
    (instruction : Arm64.Instr) (index next : Nat)
    (sourcePC : source.machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*index))
    (otherPC : other.machine.pc = BitVec.ofNat 64 (shadowBase run)+BitVec.ofNat 64 (4*index))
    (nextPC : (Word.exec instruction source).machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*next))
    (sequential : Recipe.sequential instruction = true) :
    (Word.exec instruction other).machine.pc = BitVec.ofNat 64 (shadowBase run)+BitVec.ofNat 64 (4*next) := by
  change (Arm64.exec instruction other.machine).pc = _
  change (Arm64.exec instruction source.machine).pc = _ at nextPC
  rw [Recipe.sequential_pc _ _ sequential] at nextPC ⊢
  exact twin_relative_pc run source.machine other.machine index next 4 sourcePC otherPC nextPC

theorem twin_return_pc (run : Run) (source other : FragmentV1Machine.State)
    (next : Nat) (nextBound : next < 8985)
    (link : twinWord run (source.machine.x 30) (other.machine.x 30))
    (nextPC : (Word.exec (.branchReg 30 true) source).machine.pc =
      BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*next)) :
    (Word.exec (.branchReg 30 true) other).machine.pc =
      BitVec.ofNat 64 (shadowBase run)+BitVec.ofNat 64 (4*next) := by
  obtain ⟨tag,left,right⟩ := link
  change source.machine.x 30 = _ at nextPC
  change other.machine.x 30 = _
  by_cases host : tag = 0
  · subst tag
    have hostPC : run.target.machine.x 30 = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*next) := by
      rw [ControlExecution.origin,if_pos rfl] at left
      rw [left] at nextPC
      exact nextPC
    exact False.elim (reference_host_excluded run next nextBound hostPC)
  · rw [ControlExecution.origin,if_neg host] at left right
    rw [left] at nextPC
    rw [right]
    bv_omega

end SClean.Split.Safety
