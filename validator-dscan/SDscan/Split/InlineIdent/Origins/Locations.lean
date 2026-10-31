import SDscan.Split.InlineIdent.Original
import SShape.Lookup
import SShape.Split.Control.Proof
import SClean.ReservedPath

/-! [inferred] Recover current shaped words and the retained frame base at actual prefixes.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — location and reserved facts come from the closed predecessor run.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem origin_shaped_current (a : EntryInput) (s : FragmentV1Machine.State) (instruction : Instr)
    (entry : s.entry.input.imageBase = a.imageBase) (index : Nat) (bound : index < 4359)
    (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 (4*index))
    (located : ∃ j, j < SShape.shapedImage.intentions.length ∧ SShape.shapedImage.intentions[j]? = some instruction ∧
      s.machine.pc = s.entry.input.imageBase+BitVec.ofNat 64 (4*j)) : instruction = SShape.Certificate.target index := by
  obtain ⟨j,within,word,position⟩ := located
  rw [SShape.DecodeFacts.instruction_count] at within
  rw [entry,pc] at position
  have encoded : BitVec.ofNat 64 (4*index) = BitVec.ofNat 64 (4*j) := by bv_omega
  have numeric := congrArg BitVec.toNat encoded
  simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show 4*index < 2^64 by omega),
    Nat.mod_eq_of_lt (show 4*j < 2^64 by omega)] at numeric
  have equal : j = index := by omega
  subst j
  have lookup := SShape.Lookup.target index bound
  rw [word] at lookup
  exact Option.some.inj lookup

theorem origin_prefix_base (old : SShape.Run) (head tail : List Instr) (split : old.shaped = head++tail) :
    (Word.execute head old.target).machine.x 6 = old.a.frames := by
  have located := (SShape.Split.Control.proof old).1
  rw [split,Word.located_append] at located
  have reserved := SClean.ReservedPath.execute head old.target (fun instruction member =>
    SShape.shaped_placement.2.2.2.2.2.2.2.2.2.2.1 instruction
      (Word.located_member SShape.shapedImage head old.target located.1 instruction member))
  exact reserved.2.1.trans old.machine.2.2.2.2.2.2.2.2

#print axioms origin_prefix_base
end SDscan.Split.InlineIdent
