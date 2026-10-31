import SDscan.Split.Line.StoreMonitor

/-! [inferred] The scalar root LF byte load uses the actual input source,
conditional only on source store protection.
-- @ref LLP 0002.003#34-producers — recover the scalar read address from the checked root and cursor monitors.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem root_byte_masks : rootAt (rootRow 79) 1 = 2 ∧ rootAt (rootRow 79) 9 = 1 := by decide +kernel

theorem root_byte_domain (run : Run 3) (trace : SourceTrace run)
    (stores : SourceStoreScope run trace) (instruction : Instr) (rest : List Instr)
    (source : FragmentV1Machine.State) (history : History run trace (instruction::rest) source)
    (position : sourceIndex run source = 79) : ReadDomain run instruction source.machine := by
  have monitored := source_monitored run trace (store_structural_provenance run trace stores)
    history.headCode instruction rest history.split
  rw [←history.atState] at monitored
  dsimp only at monitored
  rw [position] at monitored
  have pointer := monitored.1 1 (by decide) 1
  have length := monitored.1 9 (by decide) 0
  rw [root_byte_masks.1] at pointer
  rw [root_byte_masks.2] at length
  have pointer : source.machine.x 1 = run.a.source := pointer rfl
  have length : source.machine.x 9 = BitVec.ofNat 64 run.a.n := length rfl
  have bound : (source.machine.x 13).toNat < run.a.n := by
    have inside := monitored.2
    change (source.machine.x 13).toNat < (source.machine.x 9).toNat at inside
    rw [length,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by have h : run.a.n ≤ 16777214 := run.contract.1; omega)] at inside
    exact inside
  have actual := history.position.2.1
  rw [position] at actual
  have pinned : codeAt 79 = some (.memory true .b 0 1 (.reg 13 .uxtx 0)) := by decide +kernel
  rw [pinned] at actual
  have same := Option.some.inj actual
  subst instruction
  intro size rt rn mode equal
  cases equal
  intro byte small
  have byteEq : byte = 0 := by change byte < 1 at small; omega
  subst byte
  simp only [Arm64.address,Arm64.extend,Arm64.State.readX,BitVec.shiftLeft_zero,BitVec.setWidth_eq,BitVec.add_zero]
  change SharedByte run (source.machine.x 1 + source.machine.x 13)
  rw [pointer]
  have encoded : source.machine.x 13 = BitVec.ofNat 64 (source.machine.x 13).toNat := by simp
  rw [encoded]
  exact shared_source run (source.machine.x 13).toNat (by omega)

#print axioms root_byte_domain
end SDscan.Split.Line
