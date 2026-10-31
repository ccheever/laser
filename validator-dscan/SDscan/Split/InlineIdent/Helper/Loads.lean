import SDscan.Split.InlineIdent.Helper.Code
import SDscan.Split.InlineIdent.Helper.Classifier
import SDscan.Split.InlineIdent.Helper.Boundary
import SShape.Split.Control.HeapSteps

/-! [inferred] Actual unaligned Q loads at cursor and cursor+1.
No input alignment hypothesis is introduced.
-- @ref LLP 0002.003#118-s4-the-route — use the unchanged readable padding contract.
-/
namespace SDscan.Split.InlineIdent.Helper
open Validator Showcase Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem load_values (s : Arm64.State) :
    (Lower.execList loadCode s).v 0 = s.mem.readLE (s.x 1+s.x 11) 16 ∧
    (Lower.execList loadCode s).v 1 = s.mem.readLE (s.x 1+s.x 11+1) 16 := by
  simp [loadCode,targetCode,Arm64.execAdd,Arm64.operand,Arm64.shift,
    Arm64.State.read,Arm64.State.write,Arm64.Width.bits,Lower.add_value,
    Arm64.State.readX,Arm64.State.writeX,Arm64.execMemory,Arm64.address,
    Arm64.writeback,Arm64.State.writeV,show (0 : Fin 32).val = 0 from rfl,
    show (1 : Fin 32).val = 1 from rfl]

theorem load_constants (s : Arm64.State) (constants : Constants s) :
    Constants (Lower.execList loadCode s) := by
  simpa [loadCode,targetCode,Constants,Arm64.execAdd,Arm64.operand,Arm64.shift,
    Arm64.State.read,Arm64.State.write,Arm64.Width.bits,Lower.add_value,
    Arm64.State.readX,Arm64.State.writeX,Arm64.execMemory,Arm64.address,
    Arm64.writeback,Arm64.State.writeV,
    show (16 : Fin 32).val = 16 from rfl,show (17 : Fin 32).val = 17 from rfl,
    show (18 : Fin 32).val = 18 from rfl,show (19 : Fin 32).val = 19 from rfl,
    show (20 : Fin 32).val = 20 from rfl,show (21 : Fin 32).val = 21 from rfl,
    show (22 : Fin 32).val = 22 from rfl] using constants

def blockCode : List Arm64.Instr := loadCode++classifierCode++maskCode

theorem block_mask (s : Arm64.State) (constants : Constants s)
    (source : Addr) (cursor : Nat) (base : s.x 1 = source)
    (position : s.x 11 = BitVec.ofNat 64 cursor) :
    (Lower.execList blockCode s).x 0 =
      boundaryMask (fun i => ScanSpec.identKeep s.mem source (cursor+i)) := by
  have values := load_values s
  have meaning := classifier_mask (Lower.execList loadCode s) (load_constants s constants)
  change (Lower.execList (loadCode++(classifierCode++maskCode)) s).x 0 = _
  rw [Lower.execList_append,meaning,values.1,values.2,base,position]
  unfold boundaryMask
  apply pack_congr
  intro i bound
  dsimp only
  apply congrArg (fun yes : Bool => if yes then (0#4) else 15)
  rw [lane_load s.mem _ i bound,lane_load s.mem _ i bound]
  unfold ScanSpec.identKeep ScanSpec.byteAt
  congr 2 <;> bv_omega

theorem target_no_stores : ∀ instruction ∈ targetCode.toList,
    SShape.Split.Control.nonStoring instruction = true := by
  have checked : targetCode.toList.all SShape.Split.Control.nonStoring = true := by decide +kernel
  exact fun instruction member => List.all_eq_true.mp checked instruction member

theorem block_no_stores : ∀ instruction ∈ blockCode,
    SShape.Split.Control.nonStoring instruction = true := by
  have checked : blockCode.all SShape.Split.Control.nonStoring = true := by decide +kernel
  exact fun instruction member => List.all_eq_true.mp checked instruction member

theorem block_memory (s : FragmentV1Machine.State) :
    ∀ address, (Word.execute blockCode s).machine.mem address = s.machine.mem address ∧
      (Word.execute blockCode s).initialized address = s.initialized address :=
  SShape.Split.Control.nonStoring_frame blockCode s block_no_stores

#print axioms block_mask
end SDscan.Split.InlineIdent.Helper
