import SDscan.Split.Line.BaselinePath
import SDscan.Split.Line.BaselineStores
import SDscan.Split.Line.ContextHeap

/-! [inferred] Every actual scalar-baseline data read uses bytes initially
shared by the line predecessor and line target. Pool bytes are justified by
both canonical pool matches, not by treating the entire image as data.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — connect proved predecessor domains to the precise line image overlay.
-/
namespace SDscan.Split.Line.Baseline
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem shared_pool (run : Run 3) (byte : Nat) (bound : byte < 309) :
    SharedByte run (run.a.imageBase+24108+BitVec.ofNat 64 byte) := by
  have source := Reference.admitted 3 run.a run.memory run.target run.contract run.machine run.entry
  have target := SPromote.ContractMemory.machine run.a run.memory run.target run.contract run.machine
  have found : run.a.pools.find? (·.name == SClean.PoolBytes.threshold.name) =
      some ⟨SClean.PoolBytes.threshold.name,run.a.imageBase+24108⟩ := by rw [run.entry.pools]; rfl
  have inside : byte < SClean.PoolBytes.threshold.bytes.length := by rw [SClean.PoolBytes.threshold_size]; exact bound
  have left := SClean.PoolBytes.matched lexerS3 run.a _ source.2.2.2.2.2.2.2.2.2
    _ SClean.PoolBytes.threshold_member _ found byte inside
  have right := SClean.PoolBytes.matched lexerS3 run.a _ target.2.2.2.2.2.2.2.2.2
    _ SClean.PoolBytes.threshold_member _ found byte inside
  exact left.trans right.symm

theorem domain_shared (run : Run 3) (address : Addr) (domain : Domain run.a address) : SharedByte run address := by
  rcases domain.1 with ⟨region,member,inside⟩ | ⟨byte,bound,equal⟩
  · exact shared_fixed run region member address inside
  · rw [equal]
    exact shared_pool run byte bound

theorem read_prefix (old : SShape.Run) (head : List Instr) (instruction : Instr) (tail : List Instr)
    (split : old.shaped = head++instruction::tail) :
    Primitive old.a instruction (Word.execute head old.target) := by
  have domain := shaped_domain old
  rw [split,path_append] at domain
  exact domain.2.1

theorem store_prefix (old : SShape.Run) (head : List Instr) (instruction : Instr) (tail : List Instr)
    (split : old.shaped = head++instruction::tail) :
    StorePrimitive old.a instruction (Word.execute head old.target) := by
  have scope := shaped_stores old
  rw [split,stores_append] at scope
  exact scope.2.1

#print axioms domain_shared
#print axioms read_prefix
#print axioms store_prefix
end SDscan.Split.Line.Baseline
