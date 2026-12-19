-- @ref LLP 0050.001.008#bind-a-parameter-to-its-physical-field
import FieldCases
import Entrance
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
-- @ref LLP 0050.001.008#checking-both-choices
def expected (revision : String) (before after : List String) : Placement :=
  let keys := before ++ "pc" :: after
  ⟨revision,"pcs",1,2,3,true,"Slot","pc",4*keys.length,4,
    keys.zipIdx.map (fun p => ⟨p.1,"u32",4*p.2,4,4⟩)⟩

def Layout (p : Placement) (source : String) (before after : List String) :=
  p = expected source before after ∧
  (p.columns.map Column.name).Nodup ∧
  p.columns[before.length]? = some ⟨p.field,"u32",4*before.length,4,4⟩ ∧
  p.size = 4*p.columns.length

def PlacedCall (p : Placement) (source : String) (before after : List String)
    (ws : Words) (call word atPC op target : Nat) :=
  Layout p source before after ∧
  ∃ h : before.length < p.size/4,
    Called (Field.ofLane (p.size/4) before.length h) ws call word atPC op target

def PlacedDirect (p : Placement) (source : String) (before after : List String)
    (ws : Words) (call word target : Nat) :=
  Layout p source before after ∧
  ∃ h : before.length < p.size/4,
    Direct (Field.ofLane (p.size/4) before.length h) ws call word target

-- No logical writes can cover any other column in any record.
theorem otherColumn (f : Field) (d : Laser.Edit.View) {col : Nat}
    (valid : col < f.stride) (other : col ≠ f.column) (i j : Nat) :
    4*(d.base+f.stride*i+col) ≠ f.addr d j := by
  have := f.inside
  unfold Field.addr
  rcases Nat.lt_trichotomy i j with lt|eq|gt
  · have ord := Nat.mul_le_mul_left f.stride lt
    rw [Nat.mul_succ] at ord
    omega
  · subst i; omega
  · have ord := Nat.mul_le_mul_left f.stride gt
    rw [Nat.mul_succ] at ord
    omega

theorem preserveColumn {f : Field} {d g r e w} (safe : inert f d g r e w)
    (apart : Laser.Edit.K.Product.separate ⟨e.output,8⟩ (f.region d))
    {col i : Nat} (valid : col < f.stride) (other : col ≠ f.column) (live : i < d.len) :
    let a := d.base + f.stride*i + col
    (Wide.publish (ArmBlock.Edit.replay e w) (r.see d)).read (4*a) = some (g a).toNat := by
  have ord := Nat.mul_le_mul_left f.stride live
  rw [Nat.mul_succ] at ord
  have total := Nat.le_mul_of_pos_left d.len f.positive
  simp only [Laser.Edit.K.Product.separate, Field.region] at apart
  exact safe _ (by omega) (by omega) (fun j _ => otherColumn f d valid other i j)

-- The final valid address can lie one word below 2^64. Advancing
-- x2 after its store is modular. Only the live address is dereferenced.
def edgeLane := Field.ofLane 3 2 (by decide)
example : edgeLane.addr ⟨2^62-3,1⟩ 0 = 2^64-4 ∧
    X (edgeLane.addr ⟨2^62-3,1⟩ 0 + 12) = 8 ∧
    X (4*(2^62-1) + 8) = 4 := by decide +kernel
example : (List.range 0).map (edgeLane.addr ⟨2^62-1,0⟩) = [] := rfl

#print axioms preserveColumn
end PCs.Machine
