-- @ref LLP 0050.001.008#bind-a-parameter-to-its-physical-field
import FieldCases
open ArmBlock
namespace PCs.Machine

structure Column where
  name : String
  ty : String
  offset : Nat
  size : Nat
  alignment : Nat
deriving DecidableEq

structure Placement where
  revision : String
  parameter : String
  index : Nat
  root : Nat
  count : Nat
  edit : Bool
  record : String
  field : String
  size : Nat
  alignment : Nat
  columns : List Column
deriving DecidableEq

-- The receiving host asks for a particular row schema. The order,
-- scalar type and offset matter even if the machine words coincide.
def expected (revision : String) (extra : List String) : Placement :=
  let keys := "pc" :: extra
  ⟨revision,"pcs",1,2,3,true,"Slot","pc",4*keys.length,4,
    keys.zipIdx.map (fun p => ⟨p.1,"u32",4*p.2,4,4⟩)⟩

def PlacedCall (p : Placement) (source : String) (extra : List String)
    (ws : Words) (call word atPC op target : Nat) :=
  p = expected source extra ∧
  ∃ h : 0 < p.size/4,
    Called (Field.ofStride (p.size/4) h) ws call word atPC op target

theorem PlacedCall.stride {p source extra ws call word atPC op target}
    (ok : PlacedCall p source extra ws call word atPC op target) :
    p.size = 4*(p.size/4) ∧ p.columns.head? = some ⟨"pc","u32",0,4,4⟩ := by
  rw [ok.1]
  simp [expected,List.zipIdx]

end PCs.Machine
