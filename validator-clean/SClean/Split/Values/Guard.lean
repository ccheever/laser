import SClean.Split.Values.Cursor
import SClean.ThresholdContinuation
import SClean.MappedControl

/-!
[inferred] The guarded index is an actual source-register bound. Exact source
prefixes connect the incoming comparison to the pool address, independently
of the symbolic fresh name assigned to the load's result.
-- @ref LLP 0002.003#34-producers — discharge the pool-read bound at its actual block coordinate.
-/
namespace SClean.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Position.source BlockData.blocks

theorem source_prefix (block : BlockData.Block) (shape : Symbolic.shape block = true)
    (count : Nat) (bound : count ≤ block.source.size) :
    block.source.toList.take count = (List.range count).map (fun offset => Position.source (block.start+offset)) := by
  induction count with
  | zero => rfl
  | succ count ih =>
    have within : count < block.source.size := by omega
    rw [List.take_succ_eq_append_getElem (by simpa only [Array.length_toList] using within),
      ih (by omega),List.range_succ,List.map_append]
    simp only [List.map_cons,List.map_nil,Array.getElem_toList]
    rw [(BlockShapeSound.row block shape count within).1]

set_option maxHeartbeats 0 in
theorem guard_prefix :
    (List.range 8).map (fun offset => Position.source (4982+offset)) =
      (List.range 4).map (fun offset => Position.source (4982+offset)) ++ ThresholdGuard.code 9 309 := by decide +kernel

set_option maxHeartbeats 0 in
theorem address_prefix :
    (List.range 5).map (fun offset => Position.source (4991+offset)) = ThresholdContinuation.addressCode := by decide +kernel

set_option maxHeartbeats 0 in
theorem pool_instruction : Position.source 4996 = .memory true .b 0 0 (.offset 0) := by decide +kernel

set_option maxHeartbeats 0 in
theorem address_shape : ThresholdContinuation.addressCode =
    [Recipe.move 0 9] ++ Recipe.compactConstant 1 1 ++
      [Recipe.mul 0 0 1,.adr false 1 15964,Recipe.add 0 1 0] := by decide +kernel

theorem address_value (code : Addr) (source : Arm64.State)
    (pc : source.pc = code+BitVec.ofNat 64 (4*4991)) :
    (Lower.execList ThresholdContinuation.addressCode source).x 0 = (code+35940)+source.x 9 := by
  let first := Arm64.exec (Recipe.move 0 9) source
  let second := Lower.execList (Recipe.compactConstant 1 1) first
  let third := Arm64.exec (Recipe.mul 0 0 1) second
  have firstValue : first.x 0 = source.x 9 := by
    dsimp only [first]
    rw [Recipe.move_correct]
    exact Recipe.write_reg_same source 0 _
  have secondZero : second.x 0 = source.x 9 :=
    (Recipe.compactConstant_other first 1 0 1 (by decide)).trans firstValue
  have secondOne : second.x 1 = 1 := Recipe.compactConstant_value first 1 1
  have secondPC : second.pc = first.pc+4 := rfl
  have firstPC : first.pc = source.pc+4 := by dsimp only [first]; rw [Recipe.move_correct]
  have thirdZero : third.x 0 = source.x 9 := by
    dsimp only [third]
    rw [Recipe.mul_correct]
    simp only [Recipe.write_reg_same,Recipe.read_reg_pc,secondZero,secondOne]
    bv_omega
  have thirdPC : third.pc = source.pc+12 := by
    dsimp only [third]
    rw [Recipe.mul_correct]
    change second.pc+4 = source.pc+12
    rw [secondPC,firstPC]
    bv_omega
  have expanded : Lower.execList ThresholdContinuation.addressCode source =
      Arm64.exec (Recipe.add 0 1 0) (Arm64.exec (.adr false 1 15964) third) := by
    rw [address_shape,Lower.execList_append,Lower.execList_append]
    rfl
  rw [expanded,Recipe.add_correct]
  change (Arm64.exec (.adr false 1 15964) third).x 1+(Arm64.exec (.adr false 1 15964) third).x 0 = _
  change (third.writeX (Recipe.reg 1) (third.pc+15964)).x 1+(third.writeX (Recipe.reg 1) (third.pc+15964)).x 0 = _
  rw [Recipe.write_reg_same,Recipe.write_reg_other third 1 0 _ (by decide),thirdZero,thirdPC,pc]
  bv_omega

 theorem guarded_successor (run : Run) (source target : FragmentV1Machine.State) (cursor : Cursor run source target)
    (start : cursor.block.start = 4982) (stop : cursor.block.stop = 4991)
    (last : cursor.offset+1 = cursor.block.source.size)
    (nextPC : (Word.exec cursor.block.source[cursor.offset] source).machine.pc =
      BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*4991)) :
    ((Word.exec cursor.block.source[cursor.offset] source).machine.x 9).toNat < 309 := by
  have size := cursor.certificate.sizes.1
  have offset : cursor.offset = 8 := by omega
  have instruction : cursor.block.source[cursor.offset] = .compareBranch .x64 false 0 36 := by
    rw [(cursor.certificate.row cursor.offset cursor.bound).1,start,offset]
    exact ThresholdGuard.source_branch
  have ranPrefix := source_prefix cursor.block cursor.certificate.shape cursor.offset (by omega)
  rw [start,offset,guard_prefix] at ranPrefix
  let early := Lower.execList ((List.range 4).map (fun offset => Position.source (4982+offset))) cursor.blockSource.machine
  have actual : source.machine = Lower.execList (ThresholdGuard.code 9 309) early := by
    have actual := congrArg FragmentV1Machine.State.machine cursor.blockExecution
    rw [Word.execute_machine,offset,ranPrefix,Lower.execList_append] at actual
    exact actual
  have pc := cursor.machine.sourcePC
  rw [start,offset] at pc
  have fallthrough : (Arm64.exec (.compareBranch .x64 false 0 36) source.machine).pc = source.machine.pc+4 := by
    rw [instruction] at nextPC
    change (Arm64.exec (.compareBranch .x64 false 0 36) source.machine).pc = _ at nextPC
    rw [nextPC,pc]
    exact (MappedControl.source_next (BitVec.ofNat 64 run.base) 4990).symm
  have nonzero := ThresholdGuard.compare_fallthrough source.machine 0 36 (by decide) fallthrough
  have value : (Lower.execList (ThresholdGuard.code 9 309) early).x 0 ≠ 0 := by
    have read : source.machine.read .x64 (0 : Reg) = source.machine.x 0 := rfl
    rw [read] at nonzero
    rw [←actual]
    exact nonzero
  have bounded := ThresholdGuard.bound early 9 309 value
  have kept := RegisterPath.lower (ThresholdGuard.code 9 309) 9 early ThresholdContinuation.guard_keeps
  rw [instruction]
  change (source.machine.x 9).toNat < 309
  rw [actual,kept]
  exact bounded

theorem pool_address_bound (run : Run) (source target : FragmentV1Machine.State) (cursor : Cursor run source target)
    (site : cursor.block.start+cursor.offset = 4996) :
    (sourcePool run.base).toNat ≤ (source.machine.x 0).toNat ∧
      (source.machine.x 0).toNat < (sourcePool run.base).toNat+309 := by
  have bounds := cursor.certificate.bounds cursor.offset cursor.bound
  have within := cursor.bound
  have size := cursor.certificate.sizes.1
  have block := pool_block cursor.block cursor.certificate.metadata (by omega) (by have := cursor.certificate.sizes.1; omega)
  have offset : cursor.offset = 5 := by omega
  have ranPrefix := source_prefix cursor.block cursor.certificate.shape cursor.offset (by omega)
  rw [block.1,offset,address_prefix] at ranPrefix
  have actual : source.machine = Lower.execList ThresholdContinuation.addressCode cursor.blockSource.machine := by
    have actual := congrArg FragmentV1Machine.State.machine cursor.blockExecution
    rw [Word.execute_machine,offset,ranPrefix] at actual
    exact actual
  have pc := cursor.blockPC
  rw [block.1] at pc
  have address := address_value (BitVec.ofNat 64 run.base) cursor.blockSource.machine pc
  have bound := cursor.guard block.1
  have nowrap := source_pool_nowrap run
  have numeric : (sourcePool run.base+cursor.blockSource.machine.x 9).toNat =
      (sourcePool run.base).toNat+(cursor.blockSource.machine.x 9).toNat := by
    rw [BitVec.toNat_add,Nat.mod_eq_of_lt (by omega)]
  have pointer : source.machine.x 0 = sourcePool run.base+cursor.blockSource.machine.x 9 := by
    rw [actual,address]
    rfl
  rw [pointer,numeric]
  omega

#print axioms guarded_successor
#print axioms pool_address_bound
end SClean.Split.Values
