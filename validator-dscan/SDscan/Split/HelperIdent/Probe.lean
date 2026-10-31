import SDscan.Split.HelperIdent.Vector
import Validator.Lower.Segments

/-! [inferred] The helper's two overlapping unaligned loads and actual mask.
-- @ref LLP 0002.003#35-where-the-speed-comes-from-and-the-bars — preserve lane-15 hyphen lookahead.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase ScanSpec
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem loads_values (s : Arm64.State) :
    (Lower.execList loads s).v 0 = s.mem.readLE (s.x 1+s.x 11) 16 ∧
    (Lower.execList loads s).v 1 = s.mem.readLE ((s.x 1+s.x 11)+1) 16 ∧
    (∀ r : Fin 32, 16 ≤ r.val → (Lower.execList loads s).v r = s.v r) := by
  simp [loads,targetCode,Lower.execList,Arm64.execMemory,Arm64.address,Arm64.writeback,
    Arm64.execAdd,Lower.add_value,Arm64.operand,Arm64.shift,
    State.readV,State.writeV,State.read,State.write,State.readX,State.writeX,Arm64.Width.bits]
  intro r bound
  have n0 : r.val ≠ 0 := by omega
  have n1 : r.val ≠ 1 := by omega
  have nr0 : r ≠ 0 := fun h => n0 (congrArg Fin.val h)
  have nr1 : r ≠ 1 := fun h => n1 (congrArg Fin.val h)
  simp [n0,n1,nr0,nr1]

theorem loads_constants (s : Arm64.State) (ready : Constants s) :
    Constants (Lower.execList loads s) := by
  have keep := (loads_values s).2.2
  unfold Constants at *
  simpa only [keep 16 (by decide),keep 17 (by decide),keep 18 (by decide),
    keep 19 (by decide),keep 20 (by decide),keep 21 (by decide),keep 22 (by decide)] using ready

theorem probe_mask (s : Arm64.State) (ready : Constants s) :
    (Lower.execList probe s).x 0 =
      boundaryMask (fun i => identKeep s.mem (s.x 1) ((s.x 11).toNat+i)) := by
  rw [probe_split,Lower.execList_append,Lower.execList_append,extracted_mask,
    classifier_value _ (loads_constants s ready),(loads_values s).1,(loads_values s).2.1]
  apply mask_eq
  intro i hi
  rw [IdentStep.ident_lanes _ _ i hi,lane_load _ _ i hi,lane_load _ _ i hi]
  congr 1
  unfold identKeep byteAt
  simp only [BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.add_assoc]
  congr 2
  bv_omega

theorem probe_distance (s : Arm64.State) (ready : Constants s) :
    (((Lower.execList probe s).x 0).ctz >>> 2).toNat =
      boundary (fun i => identKeep s.mem (s.x 1) ((s.x 11).toNat+i)) 0 16 := by
  rw [probe_mask s ready]
  exact mask_boundary _

theorem probe_frame (s : Arm64.State) :
    (Lower.execList probe s).mem = s.mem ∧
    (Lower.execList probe s).pc = s.pc+96 := by
  have plain : probe.all Lower.Plain = true := by decide +kernel
  exact Lower.plainList_effect probe plain s

#print axioms loads_values
#print axioms probe_mask
#print axioms probe_distance
end SDscan.Split.HelperIdent
