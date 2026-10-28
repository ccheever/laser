import Validator.Lower.FragmentV1.Paths

/-!
[inferred] Whole-word placement determines every byte of the complete image,
including canonical pool and padding bytes that are never fetched as code.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — use actual placed bytes in the source overlay adapter.
-/
namespace SPromote.PlacedBytes
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem byte (words : List (BitVec 32)) (base : Addr) (memory : Mem) (placed : Placed words base memory)
    (offset : Nat) (bound : offset < 4*words.length) :
    memory (base+BitVec.ofNat 64 offset) = (words[offset/4]?.getD 0).extractLsb' (8*(offset%4)) 8 := by
  have indexBound : offset/4 < words.length := by omega
  have decoded := placed (offset/4) indexBound
  have extracted := congrArg (fun word : BitVec 32 => word.extractLsb' (8*(offset%4)) 8) decoded
  rw [Showcase.readLE_byte memory (base+BitVec.ofNat 64 (4*(offset/4))) 4 (offset%4) (by omega)] at extracted
  have offsetEq : 4*(offset/4)+offset%4 = offset := by omega
  rw [BitVec.add_assoc,←BitVec.ofNat_add,offsetEq] at extracted
  simpa only [List.getElem?_eq_getElem indexBound,Option.getD_some] using extracted

#print axioms byte
end SPromote.PlacedBytes
