import Validator.Lower.FragmentV1.Expressions
import Validator.Lower.FragmentV1.ShiftIR

/-!
[inferred] Recursive operand trees compose through the actual spill/reload
prefix even when the two integer widths differ. Comparisons and guarded
shifts reuse this prefix rather than assuming both values in scratch registers.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — protect recursive operands across scratch-register reuse.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
namespace Expression
open Recipe
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

def pairCode (slots : Nat → Nat) (depth : Nat) (lhs : Tree leftWidth) (rhs : Tree rightWidth) :
    List Arm64.Instr :=
  lhs.code slots (depth+1) ++ [save slots depth] ++ rhs.code slots (depth+1) ++
    [move 1 0, restore slots depth]

theorem pairCode_register_frame (lhs : Tree leftWidth) (rhs : Tree rightWidth)
    (slots : Nat → Nat) (depth : Nat) (s : Arm64.State) (q : Fin 31) (h0 : q ≠ 0) (h1 : q ≠ 1) :
    (Lower.execList (pairCode slots depth lhs rhs) s).x q = s.x q := by
  simp [pairCode, restore, save, load_offset, store_offset, move_correct, write_reg_other,
    h0, h1, Tree.register_frame]

theorem pairCode_memory_frame (lhs : Tree leftWidth) (rhs : Tree rightWidth)
    (slots : Nat → Nat) (depth limit : Nat) (s : Arm64.State) (base addr : Addr)
    (hb : s.x 6 = base) (hl : depth+1+lhs.height < limit) (hr : depth+1+rhs.height < limit)
    (ho : Outside base slots depth limit addr) :
    (Lower.execList (pairCode slots depth lhs rhs) s).mem addr = s.mem addr := by
  let first := Lower.execList (lhs.code slots (depth+1)) s
  let spilled := Arm64.exec (save slots depth) first
  have hbase : first.x 6 = base := (lhs.register_frame slots (depth+1) s 6 (by decide) (by decide)).trans hb
  have hsbase : spilled.x 6 = base := by simp [spilled, save, store_offset, hbase]
  have hleft := lhs.memory_frame slots (depth+1) limit s base addr hb hl
    (fun k hk hkl j hj => ho k (by omega) hkl j hj)
  have hright := rhs.memory_frame slots (depth+1) limit spilled base addr hsbase hr
    (fun k hk hkl j hj => ho k (by omega) hkl j hj)
  have hstore : spilled.mem addr = first.mem addr := by
    change (Arm64.exec (save slots depth) first).mem addr = first.mem addr
    rw [save, store_offset first .x 0 6 _ (by decide), hbase]
    exact Showcase.writeLE_frame _ _ _ _ _ (fun j hj => ho depth (by omega) (by omega) j hj)
  simp only [pairCode, Lower.execList_append, Lower.execList_cons, Lower.execList_nil]
  change (Arm64.exec (restore slots depth) (Arm64.exec (move 1 0)
    (Lower.execList (rhs.code slots (depth+1)) spilled))).mem addr = s.mem addr
  simpa [restore, load_offset, move_correct] using hright.trans (hstore.trans hleft)

theorem pairCode_values (lhs : Tree leftWidth) (rhs : Tree rightWidth)
    (slots : Nat → Nat) (depth limit : Nat) (s : Arm64.State) (base : Addr)
    (hb : s.x 6 = base) (hl : depth+1+lhs.height < limit) (hr : depth+1+rhs.height < limit)
    (hd : SlotsDisjoint base slots limit) (hil : lhs.RegisterInputs s) (hir : rhs.RegisterInputs s) :
    let final := Lower.execList (pairCode slots depth lhs rhs) s
    final.x 0 = lhs.value.setWidth 64 ∧ final.x 1 = rhs.value.setWidth 64 := by
  let first := Lower.execList (lhs.code slots (depth+1)) s
  let spilled := Arm64.exec (save slots depth) first
  let second := Lower.execList (rhs.code slots (depth+1)) spilled
  have hbase : first.x 6 = base := (lhs.register_frame slots (depth+1) s 6 (by decide) (by decide)).trans hb
  have hsbase : spilled.x 6 = base := by simp [spilled, save, store_offset, hbase]
  have htbase : second.x 6 = base :=
    (rhs.register_frame slots (depth+1) spilled 6 (by decide) (by decide)).trans hsbase
  have hleft : first.x 0 = lhs.value.setWidth 64 := lhs.correct slots (depth+1) limit s base hb hl hd hil
  have hrinputs : rhs.RegisterInputs spilled := rhs.inputs_frame s spilled hir
    (fun r h0 h1 => by
      change (Arm64.exec (save slots depth) first).x r = s.x r
      rw [save, store_offset first .x 0 6 _ (by decide)]
      exact lhs.register_frame slots (depth+1) s r h0 h1)
  have hright : second.x 0 = rhs.value.setWidth 64 :=
    rhs.correct slots (depth+1) limit spilled base hsbase hr hd hrinputs
  have hslot : second.mem.readLE (base+BitVec.ofNat 64 (slots depth)) 8 = lhs.value.setWidth 64 := by
    have hm : second.mem.readLE (base+BitVec.ofNat 64 (slots depth)) 8 =
        spilled.mem.readLE (base+BitVec.ofNat 64 (slots depth)) 8 := by
      apply Lower.readLE_congr
      intro j hj
      apply rhs.memory_frame slots (depth+1) limit spilled base _ hsbase hr
      intro k hk hkl i hi
      exact hd depth (by omega) k hkl (by omega) j hj i hi
    rw [hm]
    change (Arm64.exec (save slots depth) first).mem.readLE
      (base+BitVec.ofNat 64 (slots depth)) 8 = lhs.value.setWidth 64
    rw [save, store_offset first .x 0 6 (BitVec.ofNat 64 (slots depth)) (by decide), hbase]
    change (first.mem.writeLE (base+BitVec.ofNat 64 (slots depth)) 8 (first.x 0)).readLE
      (base+BitVec.ofNat 64 (slots depth)) 8 = lhs.value.setWidth 64
    rw [readLE_writeLE _ _ 8 _ (by decide), hleft]
  simp only [pairCode, Lower.execList_append, Lower.execList_cons, Lower.execList_nil]
  change (Arm64.exec (restore slots depth) (Arm64.exec (move 1 0) second)).x 0 = _ ∧
    (Arm64.exec (restore slots depth) (Arm64.exec (move 1 0) second)).x 1 = _
  simp [restore, load_offset, move_correct, htbase, Arm64.Size.bytes, hslot, hright]

theorem compare_trees (lhs rhs : Tree width) (slots : Nat → Nat) (depth limit : Nat)
    (s : Arm64.State) (base : Addr) (sign : Signedness) (op : CompareOp)
    (hb : s.x 6 = base) (hl : depth+1+lhs.height < limit) (hr : depth+1+rhs.height < limit)
    (hd : SlotsDisjoint base slots limit) (hil : lhs.RegisterInputs s) (hir : rhs.RegisterInputs s) :
    (Lower.execList (pairCode slots depth lhs rhs ++ comparisonCode width sign op) s).x 0 =
      valueBits (.bool (op.value sign lhs.value rhs.value)) := by
  have h := pairCode_values lhs rhs slots depth limit s base hb hl hr hd hil hir
  rw [Lower.execList_append]
  exact comparisonCode_value _ width sign op lhs.value rhs.value h.1 h.2

theorem shift_trees (lhs : Tree width) (rhs : Tree countWidth) (slots : Nat → Nat) (depth limit : Nat)
    (s : Arm64.State) (base : Addr) (sign : Signedness) (left : Bool)
    (hb : s.x 6 = base) (hl : depth+1+lhs.height < limit) (hr : depth+1+rhs.height < limit)
    (hd : SlotsDisjoint base slots limit) (hil : lhs.RegisterInputs s) (hir : rhs.RegisterInputs s)
    (hcount : rhs.value.toNat < width.bits) :
    (Lower.execList (pairCode slots depth lhs rhs ++ shiftCode width sign left) s).x 0 =
      valueBits (.bits width (shiftValue sign left lhs.value rhs.value.toNat)) := by
  have h := pairCode_values lhs rhs slots depth limit s base hb hl hr hd hil hir
  rw [Lower.execList_append]
  exact shiftCode_value _ width countWidth sign left lhs.value rhs.value h.1 h.2 hcount

theorem compare_source (lhs rhs : Tree width) (f : Frame) (s : Showcase.FragmentV1.State)
    (sign : Signedness) (op : CompareOp) (hl : lhs.SourceInputs f s) (hr : rhs.SourceInputs f s) :
    Showcase.FragmentV1.eval f s (.binary op.ir sign lhs.source rhs.source) =
      .ok (.bool (op.value sign lhs.value rhs.value)) := by
  simp only [Showcase.FragmentV1.eval, lhs.source_eval f s hl, rhs.source_eval f s hr,
    bind, Except.bind]
  exact comparison_evalBinary op width sign lhs.value rhs.value

theorem shift_source (lhs : Tree width) (rhs : Tree countWidth) (f : Frame)
    (s : Showcase.FragmentV1.State) (sign : Signedness) (left : Bool)
    (hl : lhs.SourceInputs f s) (hr : rhs.SourceInputs f s) (hc : rhs.value.toNat < width.bits) :
    Showcase.FragmentV1.eval f s (.binary (if left then .shl else .shr) sign lhs.source rhs.source) =
      .ok (.bits width (shiftValue sign left lhs.value rhs.value.toNat)) := by
  simp only [Showcase.FragmentV1.eval, lhs.source_eval f s hl, rhs.source_eval f s hr,
    bind, Except.bind]
  exact shift_evalBinary width countWidth sign left lhs.value rhs.value hc

#print axioms pairCode_values
#print axioms compare_trees
#print axioms shift_trees
end Expression
end Validator.Lower.FragmentV1
