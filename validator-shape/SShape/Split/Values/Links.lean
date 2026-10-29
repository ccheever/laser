import SShape.Split.Values.Scalar

/-!
[inferred] Saved links retain source and target code origins. The generic
slot-byte transport is reused with this pass's distinct coordinate map.
-- @ref LLP 0002.003#34-producers — preserve the actual host LR, including private spills.
-/
namespace SShape.Split.Values.Links
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

abbrev sourceOrigin := STune.Split.Values.Links.sourceOrigin

def targetOrigin (base host : Addr) (tag : Nat) : Addr :=
  if tag = 0 then host else base+BitVec.ofNat 64 (4*Certificate.point tag)

def Tagged (base host left right : Addr) : Prop :=
  ∃ tag, tag ≤ 4419 ∧ left = sourceOrigin base host tag ∧ right = targetOrigin base host tag

abbrev LinkPairs := STune.Split.Values.Links.LinkPairs
abbrev private_link_store := STune.Split.Values.Links.private_link_store
abbrev private_link_load := STune.Split.Values.Links.private_link_load
abbrev link_pairs_outside := STune.Split.Values.Links.link_pairs_outside

attribute [local irreducible] Certificate.point Certificate.proposal

theorem sequential (base : Addr) (index : Nat) (bound : index < 4419)
    (kept : (Certificate.row index).width = true) :
    (base+BitVec.ofNat 64 (4*Certificate.point index))+4 =
      base+BitVec.ofNat 64 (4*Certificate.point (index+1)) := by
  rw [Sound.step index bound,kept]
  simp only [↓reduceIte,Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  rfl

theorem call_tagged (base host : Addr) (source target : Arm64.State) (index : Nat)
    (bound : index < 4419) (kept : (Certificate.row index).width = true)
    (left : source.pc = base+BitVec.ofNat 64 (4*index))
    (right : target.pc = base+BitVec.ofNat 64 (4*Certificate.point index)) :
    Tagged base host (source.pc+4) (target.pc+4) := by
  refine ⟨index+1,by omega,?_,?_⟩
  · simp only [sourceOrigin,STune.Split.Values.Links.sourceOrigin,show index+1 ≠ 0 by omega,↓reduceIte,left,
      Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
    rfl
  · simp only [targetOrigin,show index+1 ≠ 0 by omega,↓reduceIte,right]
    exact sequential base index bound kept

end SShape.Split.Values.Links
