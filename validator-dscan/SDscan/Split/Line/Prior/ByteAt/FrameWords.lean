/- [observed] Local adaptation of the concurrent helper lane byte-at proof, 2026-10-31; checked independently in this directory. -/
import SDscan.Split.Line.Prior.ByteAt.AtCode

/-! [inferred] Small aligned private-word facts shared by the scalar
lookahead and the caller join; no computed whole-machine trace is reduced.
-- @ref LLP 0002.003#34-producers — isolate private-store separation at individual word boundaries.
-/
namespace SDscan.Split.Line.Prior.ByteAt
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

 theorem frame_read_store (frame : Addr) (memory : Mem) (nowrap : frame.toNat+25904 ≤ 2^64)
    (left right : Fin 3238) (value : Addr) :
    (memory.writeLE (frame+BitVec.ofNat 64 (8*left.val)) 8 value).readLE
      (frame+BitVec.ofNat 64 (8*right.val)) 8 =
      if left = right then value else memory.readLE (frame+BitVec.ofNat 64 (8*right.val)) 8 := by
  by_cases same : left = right
  · rw [if_pos same,same,readLE_writeLE _ _ 8 _ (by decide)]
  · rw [if_neg same]
    exact SPromote.PrivateMemory.read_other_slot frame 3238 memory nowrap left right same value

 theorem frame_read_store_at (frame : Addr) (memory : Mem) (nowrap : frame.toNat+25904 ≤ 2^64)
    (left right : Nat) (la : left%8 = 0) (ra : right%8 = 0)
    (lb : left+8 ≤ 25904) (rb : right+8 ≤ 25904) (value : Addr) :
    (memory.writeLE (frame+BitVec.ofNat 64 left) 8 value).readLE (frame+BitVec.ofNat 64 right) 8 =
      if left = right then value else memory.readLE (frame+BitVec.ofNat 64 right) 8 := by
  let l : Fin 3238 := ⟨left/8,by omega⟩
  let r : Fin 3238 := ⟨right/8,by omega⟩
  have leq : 8*l.val = left := by dsimp [l]; omega
  have req : 8*r.val = right := by dsimp [r]; omega
  have equal : (l = r) ↔ left = right := by
    constructor
    · intro same; rw [←leq,←req,same]
    · intro same; apply Fin.ext; dsimp [l,r]; rw [same]
  simpa only [leq,req,equal] using frame_read_store frame memory nowrap l r value

 theorem frame_read_2808 (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64) :
    ∀ offset ∈ [2224,2272,2280,2808],
      (s.mem.writeLE (s.x 6+(2808#64)) 8 (s.x 30)).readLE (s.x 6+BitVec.ofNat 64 offset) 8 =
      if offset = 2808 then s.x 30 else s.mem.readLE (s.x 6+BitVec.ofNat 64 offset) 8 := by
  intro offset member
  have bounds : offset%8 = 0 ∧ offset+8 ≤ 25904 := by
    simp only [List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl <;> decide
  have same := frame_read_store_at (s.x 6) s.mem nowrap 2808 offset (by decide) bounds.1 (by decide) bounds.2 (s.x 30)
  by_cases equal : offset = 2808
  · subst offset
    exact same
  · rw [if_neg (Ne.symm equal)] at same
    rw [if_neg equal]
    exact same

end SDscan.Split.Line.Prior.ByteAt
