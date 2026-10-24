import Validator.Showcase.Utf8ProofStep

/-!
[inferred] Masked-tail bridge, including r=0 and arbitrary source padding.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — padding is erased before validation.
-/
namespace Validator.Showcase.Utf8Program
open FragmentExt Validator.Utf8

set_option maxRecDepth 10000
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

def tailBytes (m : Mem) (p : Addr) (r : Nat) : List Byte :=
  Utf8Layer.bytes m p r ++ List.replicate (64-r) 0

theorem tail_get (m : Mem) (p : Addr) (r i : Nat) :
    (tailBytes m p r)[i]?.getD (0#8) =
      if i < r then m (p + BitVec.ofNat 64 i) else (0#8) := by
  by_cases hi : i < r
  · rw [tailBytes, List.getElem?_append_left (by simpa using hi)]
    simp [Utf8Layer.bytes,hi]
  · simp [tailBytes, List.getElem?_append, hi, List.getElem?_replicate]
    split <;> rfl

def maskedLoad (m : Mem) (p : Addr) (r offset : Nat) : V128 :=
  m.readLE (p + BitVec.ofNat 64 offset) 16 &&&
    vgt (splat (BitVec.ofNat 8 r)) (indexTable offset)

/-- [inferred] Exact equality to Lookup's copied, zero-filled scratch lane. -/
theorem masked_eq_lookup (m : Mem) (p : Addr) (r offset : Nat)
    (hr : r < 64) (ho : offset ≤ 48) :
    maskedLoad m p r offset = Lookup.load ((tailBytes m p r).drop offset) := by
  apply Utf8Layer.vec_ext
  intro i hi
  have hr8 : r < 2^8 := by omega
  have hi8 : offset+i < 2^8 := by omega
  have hcmp : (BitVec.ofNat 8 (offset+i) < BitVec.ofNat 8 r) ↔ offset+i < r := by
    simp [BitVec.lt_def, Nat.mod_eq_of_lt hr8, Nat.mod_eq_of_lt hi8]
  by_cases h : offset+i < r
  · simp [maskedLoad, vgt,indexTable,Lookup.load,hi,List.getElem?_drop,tail_get,
      hcmp,h,truthByte,← BitVec.ofNat_add,BitVec.add_assoc]
    have hf : ∀ b : Byte, b &&& (255#8) = b := by decide
    exact hf _
  · simp [maskedLoad,vgt,indexTable,Lookup.load,hi,List.getElem?_drop,tail_get,hcmp,h,truthByte]

theorem tail_load_bytes (m : Mem) (p : Addr) (r : Nat) (hr : r < 64) :
    fourBytes (maskedLoad m p r 0) (maskedLoad m p r 16)
      (maskedLoad m p r 32) (maskedLoad m p r 48) = tailBytes m p r := by
  apply List.ext_getElem?
  intro i
  have hlen : (tailBytes m p r).length = 64 := by simp [tailBytes]; omega
  by_cases hi : i < 64
  · have hv : ∀ offset j, offset ≤ 48 → j < 16 →
        lane (maskedLoad m p r offset) j = (tailBytes m p r)[offset+j]?.getD 0 := by
      intro offset j ho hj
      rw [masked_eq_lookup m p r offset hr ho]
      simp [Lookup.load, lane_pack _ _ hj, List.getElem?_drop]
    have hrhs : (tailBytes m p r)[i]? = some ((tailBytes m p r)[i]?.getD 0) := by
      simp [List.getElem?_eq_getElem (show i < (tailBytes m p r).length by omega)]
    rw [hrhs]
    simp only [fourBytes, List.append_assoc, List.getElem?_append, Layer.bytes_length]
    simp only [Nat.sub_sub]
    split
    · rename_i h
      simp [Layer.bytes, List.getElem?_map, List.getElem?_range h, hv 0 i (by omega) h]
    · split
      · rename_i h
        simp [Layer.bytes, List.getElem?_map, List.getElem?_range h, hv 16 (i-16) (by omega) h,
          show 16+(i-16) = i by omega]
      · split
        · rename_i h
          simp [Layer.bytes, List.getElem?_map, List.getElem?_range h, hv 32 (i-32) (by omega) h,
            show 32+(i-32) = i by omega]
        · have h : i-48 < 16 := by omega
          simp [Layer.bytes, List.getElem?_map, List.getElem?_range h, hv 48 (i-48) (by omega) h,
            show 48+(i-48) = i by omega]
  · rw [List.getElem?_eq_none_iff.mpr (by simp [fourBytes]; omega),
      List.getElem?_eq_none_iff.mpr (by omega)]

theorem loads_correct (f : Nat) (s : State) (hr : Ready s) : ∃ t,
    FragmentExt.exec f loads s = some t ∧ t.x = s.x ∧ t.mem = s.mem ∧ Ready t ∧
    t.v 0 = s.mem.readLE (s.x 0) 16 ∧
    t.v 1 = s.mem.readLE (s.x 0+16) 16 ∧
    t.v 2 = s.mem.readLE (s.x 0+32) 16 ∧
    t.v 3 = s.mem.readLE (s.x 0+48) 16 ∧
    t.v prev = s.v prev ∧ t.v err = s.v err ∧ t.v inc = s.v inc := by
  let t := (FragmentExt.exec f loads s).getD s
  refine ⟨t, ?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_⟩
  all_goals simp [t,loads,FragmentExt.block,FragmentExt.exec,i,FragmentExt.Instr.eval,
    Showcase.Instr.eval,State.setV, Ready,prev,err,inc,h1,l1,h2,nibble,e0,f0,highBit,maxBytes] at hr ⊢
  · exact hr
  · rfl

theorem tailMasks_correct (f : Nat) (s : State) (r : Nat) (hr : Ready s)
    (hx : s.x 1 = BitVec.ofNat 64 r) : ∃ t,
    FragmentExt.exec f tailMasks s = some t ∧ t.x = s.x ∧ t.mem = s.mem ∧ Ready t ∧
    (∀ k : Fin 4, t.v ⟨k.val, by omega⟩ =
      s.v ⟨k.val, by omega⟩ &&& vgt (splat (BitVec.ofNat 8 r)) (indexTable (16*k.val))) ∧
    t.v prev = s.v prev ∧ t.v err = s.v err ∧ t.v inc = s.v inc := by
  let t := (FragmentExt.exec f tailMasks s).getD s
  refine ⟨t, ?_, ?_, ?_, ?_, ?_, ?_, ?_, ?_⟩
  all_goals try (simp [t,tailMasks,FragmentExt.block,FragmentExt.exec,i,FragmentExt.Instr.eval,
    Showcase.Instr.eval,State.setV, Ready,prev,err,inc,h1,l1,h2,nibble,e0,f0,highBit,maxBytes,
    VecOp.eval,hx] at hr ⊢)
  · exact hr
  · intro k
    have hk : k = 0 ∨ k = 1 ∨ k = 2 ∨ k = 3 := by omega
    rcases hk with rfl | rfl | rfl | rfl <;>
      simp [t,tailMasks,FragmentExt.block,FragmentExt.exec,i,FragmentExt.Instr.eval,
        Showcase.Instr.eval,State.setV,VecOp.eval,hx,Utf8Layer.low_ofNat] <;> rfl

#print axioms masked_eq_lookup
end Validator.Showcase.Utf8Program
