import SShape.Split.Values.Fields
import SShape.Split.Values.LocalFacts

-- @ref LLP 0002.003#34-producers — reconstruct the invariant after one ordinary actual instruction.
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem machine_after (run : SShape.Run) (index next : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (bound : index < 4419)
    (data : DataAfter run (Word.exec (Certificate.source index) source) (Word.exec (Checker.relocated index) target))
    (sourcePC : (Word.exec (Certificate.source index) source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*next))
    (targetPC : (Word.exec (Checker.relocated index) target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point next)) :
    MachinePair run next (Word.exec (Certificate.source index) source) (Word.exec (Checker.relocated index) target) := by
  have left := source_reserved index bound source.machine
  have right := relocated_reserved index bound target.machine
  exact ⟨pair.sourceEntry,pair.targetEntry,sourcePC,targetPC,left.2.1.trans pair.sourceBase,
    right.2.1.trans pair.targetBase,left.1.trans (pair.stack.trans right.1.symm),data.memory,data.link,data.words⟩

end SShape.Split.Values
