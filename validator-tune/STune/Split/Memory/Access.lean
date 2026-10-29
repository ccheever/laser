import STune.Split.Memory.Precedent
import STune.Split.Memory.Words
import SClean.Split.Safety.AccessFacts

/-!
[inferred] Saved links occupy designated private words. The preceding layer's
actual indirect-access classification excludes these words; borrowed words
are checked disjoint from the link set.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — protect code-origin payloads independently of ordinary data equality.
-/
namespace STune.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

abbrev OutsideLinks (frame : Addr) := SPromote.PrivateMemory.Outside frame SClean.Links.proposal.links

theorem link_bounds : SClean.Links.proposal.links.all (fun offset =>
    decide (offset%8 = 0 ∧ offset+8 ≤ 25904)) = true := by decide +kernel

theorem borrowed_separate : SPromote.Context.proposal.taken.all (fun offset =>
    decide (offset%8 = 0 ∧ offset+8 ≤ 25904) &&
      SClean.Links.proposal.links.all (fun link => decide (offset ≠ link))) = true := by decide +kernel

theorem classified_outside_links (frame code : Addr) (event : Lower.Access)
    (nowrap : frame.toNat+25904 ≤ 2^64)
    (classified : SPromote.AccessClass.Classified frame code SPromote.Context.proposal.taken event) :
    ∀ byte, byte < event.bytes → OutsideLinks frame (event.addr+BitVec.ofNat 64 byte) := by
  intro byte byteBound link member other otherBound same
  have linkBound : link%8 = 0 ∧ link+8 ≤ 25904 :=
    of_decide_eq_true (List.all_eq_true.mp link_bounds link member)
  rcases classified with data | borrowed
  · apply (data byte byteBound).1
    rw [same,SPromote.PrivateMemory.byte_toNat frame (link+other) 25904 nowrap (by omega)]
    omega
  · obtain ⟨bytes,offset,offsetMember,address⟩ := borrowed
    have checked := List.all_eq_true.mp borrowed_separate offset offsetMember
    simp only [Bool.and_eq_true,decide_eq_true_eq] at checked
    have different : offset ≠ link := of_decide_eq_true (List.all_eq_true.mp checked.2 link member)
    rw [address,BitVec.add_assoc,←BitVec.ofNat_add] at same
    have numeric := congrArg BitVec.toNat same
    rw [SPromote.PrivateMemory.byte_toNat frame (offset+byte) 25904 nowrap (by omega),
      SPromote.PrivateMemory.byte_toNat frame (link+other) 25904 nowrap (by omega)] at numeric
    omega

def precedentMemoryIdentity (index : Nat) : Bool :=
  if SClean.Position.kept index then
    match SClean.Position.target (SClean.Position.point index) with
    | .memory load size rt rn mode =>
      decide (SClean.Position.source index = .memory load size rt rn mode)
    | _ => true
  else true

def precedentMemoryChunk (chunk : Nat) : Bool :=
  (Array.range (min 64 (8985-64*chunk))).all (fun offset => precedentMemoryIdentity (64*chunk+offset))

#eval show IO Unit from do
  let bad := (Array.range 8985).filter (fun index => !precedentMemoryIdentity index)
  IO.println s!"Preceding retained memory identity: failures {bad.toList}"

#print axioms classified_outside_links
end STune.Split.Memory
