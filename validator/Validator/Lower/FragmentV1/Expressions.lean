import Validator.Lower.FragmentV1.ScalarExtras
import Validator.Lower.FragmentV1.Locations
import Validator.Lower.FragmentV1.Paths

/-!
[inferred] Recursive arithmetic slice of expression simulation, with real
left-operand spills and reloads. This slice has literal and allocated-register leaves; memory/length
leaves and short-circuit control remain separate obligations. It is not a
CompileSimulation instance.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — recursive expressions preserve older evaluation slots.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
namespace Expression
set_option backward.isDefEq.respectTransparency false
open Recipe
attribute [-simp] Lower.exec_memory

@[local simp] theorem binop_beq (a b : BinOp) : (a == b) = decide (a = b) := by
  cases a <;> cases b <;> rfl

inductive Op where
  | add | sub | mul | and | or | xor
  deriving DecidableEq

def Op.ir : Op → BinOp
  | .add => .add | .sub => .sub | .mul => .mul | .and => .and | .or => .or | .xor => .xor

def Op.bits {n : Nat} (op : Op) (a b : BitVec n) : BitVec n :=
  match op with
  | .add => a+b | .sub => a-b | .mul => a*b
  | .and => a &&& b | .or => a ||| b | .xor => a ^^^ b

def Op.instruction : Op → Arm64.Instr
  | .add => Recipe.add 0 0 1 | .sub => Recipe.sub 0 0 1 | .mul => Recipe.mul 0 0 1
  | .and => Recipe.logical .and 0 0 1 | .or => Recipe.logical .orr 0 0 1
  | .xor => Recipe.logical .eor 0 0 1

theorem Op.correct (op : Op) (s : Arm64.State) :
    Arm64.exec op.instruction s =
      {s.writeX (reg 0) (op.bits (s.x 0) (s.x 1)) with pc := s.pc+4} := by
  cases op <;> simp [instruction, bits, Recipe.add_correct, Recipe.sub_correct, mul_correct,
    logical_correct, show Arm64.Logic.and ≠ .ands by decide,
    show Arm64.Logic.orr ≠ .ands by decide, show Arm64.Logic.eor ≠ .ands by decide]

inductive Tree (width : Width) where
  | literal (value : BitVec width.bits)
  | local (name : Name) (register : Fin 31) (value : BitVec width.bits)
      (notScratch0 : register ≠ 0) (notScratch1 : register ≠ 1)
  | neg (arg : Tree width)
  | not (arg : Tree width)
  | binary (op : Op) (lhs rhs : Tree width)

def Tree.value : Tree width → BitVec width.bits
  | .literal value => value
  | .local _ _ value _ _ => value
  | .neg arg => -arg.value
  | .not arg => ~~~arg.value
  | .binary op lhs rhs => op.bits lhs.value rhs.value

def Tree.source : Tree width → Expr
  | .literal value => .lit (.bits width value)
  | .local name _ _ _ _ => .local name
  | .neg arg => .unary .neg .unsigned arg.source
  | .not arg => .unary .not .unsigned arg.source
  | .binary op lhs rhs => .binary op.ir .unsigned lhs.source rhs.source

def Tree.height : Tree width → Nat
  | .literal _ | .local .. => 0
  | .neg arg | .not arg => arg.height+1
  | .binary _ lhs rhs => max lhs.height rhs.height+1

def save (slots : Nat → Nat) (depth : Nat) : Arm64.Instr :=
  .memory false .x (reg 0) (reg 6) (.offset (BitVec.ofNat 64 (slots depth)))

def restore (slots : Nat → Nat) (depth : Nat) : Arm64.Instr :=
  .memory true .x (reg 0) (reg 6) (.offset (BitVec.ofNat 64 (slots depth)))

def Tree.code (slots : Nat → Nat) (depth : Nat) : Tree width → List Arm64.Instr
  | .literal value => compactConstant 0 (value.setWidth 64)
  | .local _ r _ _ _ => [move 0 r]
  | .neg arg => arg.code slots (depth+1) ++ [negate 0] ++ normalizeCode width 0
  | .not arg => arg.code slots (depth+1) ++ [complement 0] ++ normalizeCode width 0
  | .binary op lhs rhs => lhs.code slots (depth+1) ++ [save slots depth] ++
    rhs.code slots (depth+1) ++ [move 1 0, restore slots depth, op.instruction] ++ normalizeCode width 0

def Tree.RegisterInputs (s : Arm64.State) : Tree width → Prop
  | .literal _ => True
  | .local _ r value _ _ => s.x r = value.setWidth 64
  | .neg arg | .not arg => arg.RegisterInputs s
  | .binary _ lhs rhs => lhs.RegisterInputs s ∧ rhs.RegisterInputs s

def Tree.SourceInputs (f : Frame) (ir : Showcase.FragmentV1.State) : Tree width → Prop
  | .literal _ => True
  | .local name _ value _ _ => f.read ir name = .ok (.bits width value)
  | .neg arg | .not arg => arg.SourceInputs f ir
  | .binary _ lhs rhs => lhs.SourceInputs f ir ∧ rhs.SourceInputs f ir

theorem Tree.inputs_frame (tree : Tree width) (s t : Arm64.State)
    (h : tree.RegisterInputs s)
    (hf : ∀ r, r ≠ 0 → r ≠ 1 → t.x r = s.x r) : tree.RegisterInputs t := by
  induction tree with
  | literal _ => trivial
  | «local» name r value h0 h1 => exact (hf r h0 h1).trans h
  | neg arg ih => exact ih h
  | not arg ih => exact ih h
  | binary op lhs rhs il ir => exact ⟨il h.1, ir h.2⟩

def SlotsDisjoint (base : Addr) (slots : Nat → Nat) (limit : Nat) : Prop :=
  ∀ i, i < limit → ∀ j, j < limit → i ≠ j → ∀ a, a < 8 → ∀ b, b < 8 →
    base+BitVec.ofNat 64 (slots i)+BitVec.ofNat 64 a ≠
      base+BitVec.ofNat 64 (slots j)+BitVec.ofNat 64 b

def Outside (base : Addr) (slots : Nat → Nat) (depth limit : Nat) (addr : Addr) : Prop :=
  ∀ k, depth ≤ k → k < limit → ∀ j, j < 8 →
    addr ≠ base+BitVec.ofNat 64 (slots k)+BitVec.ofNat 64 j

theorem normalize_other (s : Arm64.State) (width : Width) (q : Fin 31) (h : q ≠ 0) :
    (Lower.execList (normalizeCode width 0) s).x q = s.x q := by
  unfold normalizeCode
  split <;> simp [Arm64.execBitfield, Arm64.State.write, Arm64.Width.bits, write_reg_other, h]

theorem normalize_mem (s : Arm64.State) (width : Width) :
    (Lower.execList (normalizeCode width 0) s).mem = s.mem := by
  unfold normalizeCode
  split <;> simp [Arm64.execBitfield, Arm64.State.write, Arm64.Width.bits, Arm64.State.writeX]

theorem Tree.register_frame (tree : Tree width) (slots : Nat → Nat) (depth : Nat)
    (s : Arm64.State) (q : Fin 31) (h0 : q ≠ 0) (h1 : q ≠ 1) :
    (Lower.execList (tree.code slots depth) s).x q = s.x q := by
  induction tree generalizing depth s with
  | literal v => exact compactConstant_other s 0 q _ h0
  | «local» name r value h0' h1' => simp [Tree.code, move_correct, write_reg_other, h0]
  | neg arg ih =>
    simp [Tree.code, normalize_other, negate_correct, write_reg_other, h0, ih]
  | not arg ih =>
    simp [Tree.code, normalize_other, complement_correct, write_reg_other, h0, ih]
  | binary op lhs rhs il ir =>
    simp [Tree.code, normalize_other, Op.correct, write_reg_other, h0, h1,
      move_correct, save, restore, store_offset, load_offset, il, ir]

theorem Tree.memory_frame (tree : Tree width) (slots : Nat → Nat) (depth limit : Nat)
    (s : Arm64.State) (base addr : Addr) (hb : s.x 6 = base)
    (hfit : depth+tree.height < limit) (ho : Outside base slots depth limit addr) :
    (Lower.execList (tree.code slots depth) s).mem addr = s.mem addr := by
  induction tree generalizing depth s with
  | literal v => rw [Tree.code, compactConstant_mem]
  | «local» name r value h0 h1 => simp [Tree.code, move_correct]
  | neg arg ih =>
    rw [Tree.code, Lower.execList_append, normalize_mem]
    simp only [Lower.execList_append, Lower.execList_cons, Lower.execList_nil,
      negate_correct, write_reg_mem]
    exact ih (depth+1) s hb (by simp [Tree.height] at hfit; omega)
      (fun k hk hl j hj => ho k (by omega) hl j hj)
  | not arg ih =>
    rw [Tree.code, Lower.execList_append, normalize_mem]
    simp only [Lower.execList_append, Lower.execList_cons, Lower.execList_nil,
      complement_correct, write_reg_mem]
    exact ih (depth+1) s hb (by simp [Tree.height] at hfit; omega)
      (fun k hk hl j hj => ho k (by omega) hl j hj)
  | binary op lhs rhs il ir =>
    have hl : depth+1+lhs.height < limit := by simp [Tree.height] at hfit; omega
    have hr : depth+1+rhs.height < limit := by simp [Tree.height] at hfit; omega
    have hd : depth < limit := by simp [Tree.height] at hfit; omega
    let first := Lower.execList (lhs.code slots (depth+1)) s
    have hbase : first.x 6 = base := (lhs.register_frame slots (depth+1) s 6 (by decide) (by decide)).trans hb
    have hbefore := il (depth+1) s hb hl (fun k hk hl j hj => ho k (by omega) hl j hj)
    let spilled := Arm64.exec (save slots depth) first
    have hsbase : spilled.x 6 = base := by simp [spilled, save, store_offset, hbase]
    have hafter := ir (depth+1) spilled hsbase hr (fun k hk hl j hj => ho k (by omega) hl j hj)
    have hstore : spilled.mem addr = first.mem addr := by
      rw [show spilled = { first with
        mem := first.mem.writeLE (base+BitVec.ofNat 64 (slots depth)) 8 (first.x 0)
        pc := first.pc+4 } by simp [spilled, save, store_offset, hbase, Arm64.Size.bytes]]
      exact Showcase.writeLE_frame _ _ _ _ _ (fun j hj => ho depth (by omega) hd j hj)
    have htail : (Lower.execList [move 1 0, restore slots depth, op.instruction]
        (Lower.execList (rhs.code slots (depth+1)) spilled)).mem =
        (Lower.execList (rhs.code slots (depth+1)) spilled).mem := by
      simp [move_correct, restore, load_offset, Op.correct]
    rw [Tree.code, Lower.execList_append, normalize_mem]
    simp only [Lower.execList_append, Lower.execList_cons, Lower.execList_nil]
    change (Lower.execList [move 1 0, restore slots depth, op.instruction]
      (Lower.execList (rhs.code slots (depth+1)) spilled)).mem addr = s.mem addr
    rw [htail]
    exact hafter.trans (hstore.trans hbefore)

theorem trunc_neg (width : Width) (v : Addr) :
    (-v).setWidth width.bits = -(v.setWidth width.bits) := by
  have hw : width.bits ≤ 64 := by cases width <;> decide
  have hone : (1 : Addr).setWidth width.bits = 1 := by cases width <;> rfl
  simp [BitVec.neg_eq_not_add, BitVec.setWidth_add _ _ hw, BitVec.setWidth_not hw]
  exact hone

theorem trunc_sub (width : Width) (a b : Addr) :
    (a-b).setWidth width.bits = a.setWidth width.bits-b.setWidth width.bits := by
  have hw : width.bits ≤ 64 := by cases width <;> decide
  simp only [BitVec.sub_eq_add_neg, BitVec.setWidth_add _ _ hw, trunc_neg]

theorem narrow_op (width : Width) (op : Op) (a b : BitVec width.bits) :
    ((op.bits (a.setWidth 64) (b.setWidth 64)).setWidth width.bits).setWidth 64 =
      (op.bits a b).setWidth 64 := by
  have hw : width.bits ≤ 64 := by cases width <;> decide
  cases op <;> simp [Op.bits, BitVec.setWidth_add _ _ hw, trunc_sub,
    BitVec.setWidth_mul _ _ hw, BitVec.setWidth_setWidth_of_le _ hw]

/-- The induction protects the left operand in its slot while simulating the
right subtree, whose stores occur only at greater depths. -/
theorem Tree.correct (tree : Tree width) (slots : Nat → Nat) (depth limit : Nat)
    (s : Arm64.State) (base : Addr) (hb : s.x 6 = base)
    (hfit : depth+tree.height < limit) (hd : SlotsDisjoint base slots limit)
    (hinputs : tree.RegisterInputs s) :
    (Lower.execList (tree.code slots depth) s).x 0 = tree.value.setWidth 64 := by
  induction tree generalizing depth s with
  | literal v => exact compactConstant_value s 0 _
  | «local» name r value h0 h1 => simpa [Tree.code, Tree.value, Tree.RegisterInputs, move_correct] using hinputs
  | neg arg ih =>
    have hw : width.bits ≤ 64 := by cases width <;> decide
    simpa [Tree.code, Tree.value, normalizeCode_value, negate_correct, ih (depth+1) s hb (by
      simp [Tree.height] at hfit; omega) hinputs, trunc_neg,
      BitVec.setWidth_setWidth_of_le _ hw]
  | not arg ih =>
    have hw : width.bits ≤ 64 := by cases width <;> decide
    simp [Tree.code, Tree.value, normalizeCode_value, complement_correct,
      ih (depth+1) s hb (by simp [Tree.height] at hfit; omega) hinputs,
      BitVec.setWidth_not hw, BitVec.setWidth_setWidth_of_le _ hw]
  | binary op lhs rhs il ir =>
    have hl : depth+1+lhs.height < limit := by simp [Tree.height] at hfit; omega
    have hr : depth+1+rhs.height < limit := by simp [Tree.height] at hfit; omega
    have hdepth : depth < limit := by simp [Tree.height] at hfit; omega
    let first := Lower.execList (lhs.code slots (depth+1)) s
    let spilled := Arm64.exec (save slots depth) first
    let second := Lower.execList (rhs.code slots (depth+1)) spilled
    have hbase : first.x 6 = base := (lhs.register_frame slots (depth+1) s 6 (by decide) (by decide)).trans hb
    have hsbase : spilled.x 6 = base := by simp [spilled, save, store_offset, hbase]
    have htbase : second.x 6 = base :=
      (rhs.register_frame slots (depth+1) spilled 6 (by decide) (by decide)).trans hsbase
    have hleft : first.x 0 = lhs.value.setWidth 64 := il (depth+1) s hb hl hinputs.1
    have hrinputs : rhs.RegisterInputs spilled := rhs.inputs_frame s spilled hinputs.2
      (fun r h0 h1 => by
        change (Arm64.exec (save slots depth) first).x r = s.x r
        rw [save, store_offset first .x 0 6 _ (by decide)]
        exact lhs.register_frame slots (depth+1) s r h0 h1)
    have hright : second.x 0 = rhs.value.setWidth 64 := ir (depth+1) spilled hsbase hr hrinputs
    have hslot : second.mem.readLE (base+BitVec.ofNat 64 (slots depth)) 8 = lhs.value.setWidth 64 := by
      have hm : second.mem.readLE (base+BitVec.ofNat 64 (slots depth)) 8 =
          spilled.mem.readLE (base+BitVec.ofNat 64 (slots depth)) 8 := by
        apply Lower.readLE_congr
        intro j hj
        apply rhs.memory_frame slots (depth+1) limit spilled base _ hsbase hr
        intro k hk hkl i hi
        exact hd depth hdepth k hkl (by omega) j hj i hi
      rw [hm]
      change (Arm64.exec (save slots depth) first).mem.readLE
        (base+BitVec.ofNat 64 (slots depth)) 8 = lhs.value.setWidth 64
      rw [save, store_offset first .x 0 6 (BitVec.ofNat 64 (slots depth)) (by decide), hbase]
      change (first.mem.writeLE (base+BitVec.ofNat 64 (slots depth)) 8 (first.x 0)).readLE
        (base+BitVec.ofNat 64 (slots depth)) 8 = lhs.value.setWidth 64
      rw [readLE_writeLE _ _ 8 _ (by decide), hleft]
    have hmoved : (Arm64.exec (move 1 0) second).x 6 = base := by
      simpa [move_correct, htbase] using htbase
    have hload : (Arm64.exec (restore slots depth) (Arm64.exec (move 1 0) second)).x 0 =
        lhs.value.setWidth 64 := by simp [restore, load_offset, move_correct, htbase, Arm64.Size.bytes, hslot]
    have harg : (Arm64.exec (restore slots depth) (Arm64.exec (move 1 0) second)).x 1 =
        rhs.value.setWidth 64 := by simp [restore, load_offset, move_correct, hright]
    have hfinish : (Lower.execList ([move 1 0, restore slots depth, op.instruction] ++
        normalizeCode width 0) second).x 0 = (op.bits lhs.value rhs.value).setWidth 64 := by
      rw [Lower.execList_append, normalizeCode_value]
      simp only [Lower.execList_cons, Lower.execList_nil, Op.correct, write_reg_same, hload, harg]
      exact narrow_op width op lhs.value rhs.value
    simpa only [Tree.code, Lower.execList_append, Lower.execList_cons, Lower.execList_nil,
      Tree.value] using hfinish

theorem Tree.source_eval (tree : Tree width) (frame : Frame) (ir : Showcase.FragmentV1.State)
    (hinputs : tree.SourceInputs frame ir) :
    Showcase.FragmentV1.eval frame ir tree.source = .ok (.bits width tree.value) := by
  induction tree with
  | literal v => rfl
  | «local» name r value h0 h1 => exact hinputs
  | neg arg ih =>
    simp [Tree.source, Tree.value, Showcase.FragmentV1.eval, ih hinputs, evalUnary,
      pure, bind, Except.bind, Except.pure]
  | not arg ih =>
    simp [Tree.source, Tree.value, Showcase.FragmentV1.eval, ih hinputs, evalUnary,
      pure, bind, Except.bind, Except.pure]
  | binary op lhs rhs il ir =>
    cases op <;> simp [Tree.source, Tree.value, Op.ir, Op.bits,
      Showcase.FragmentV1.eval, il hinputs.1, ir hinputs.2, evalBinary, pure, bind, Except.bind, Except.pure]

/-- Actual encoded expression run. Located/Safe are local path obligations;
placement supplies decoding, and the recursive theorem supplies the IR value. -/
theorem Tree.encoded (tree : Tree width) (slots : Nat → Nat) (depth limit : Nat)
    (p : Program) (image : Image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (hp : ImagePlacement p image) (h : StateRel p image a ir s)
    (hfit : depth+tree.height < limit) (hd : SlotsDisjoint a.frames slots limit)
    (hregs : tree.RegisterInputs s.machine) (hir : tree.SourceInputs ir.frame ir.state)
    (hl : Word.Located image (tree.code slots depth) s)
    (hs : Word.Safe (tree.code slots depth) s) :
    ∃ t, FragmentV1Machine.run (tree.code slots depth).length s = some t ∧
      Showcase.FragmentV1.eval ir.frame ir.state tree.source = .ok (.bits width tree.value) ∧
      t.machine.x 0 = valueBits (.bits width tree.value) ∧
      image.machine.dataSafe a (tree.code slots depth).length s ∧
      image.machine.fetchedPCsValid (tree.code slots depth).length s := by
  have hn : a.imageBase.toNat+4*image.words.length ≤ 2^64 := by
    rw [← h.extent]
    exact h.artifactEntry.noWrap
  have hsnap := h.snapshot.1
  have hf := Word.path_fetched p image (tree.code slots depth) s hp
    (by simpa only [hsnap] using h.placed)
    (Word.compatibleRegions_of_stateRel p image a ir s h)
    (by rw [hsnap]; exact h.snapshot.2)
    (by simpa only [hsnap] using h.artifactEntry.aligned)
    (by simpa only [hsnap] using hn) (by simpa only [hsnap] using h.extent) hl hs
  refine ⟨Word.execute (tree.code slots depth) s, Word.run_of_decodes _ _ hf.1,
    tree.source_eval ir.frame ir.state hir, ?_, Word.dataSafe _ _ hsnap hf.1 hs,
    Word.fetchedPCsValid image.toArtifact _ _ hf.1 hf.2⟩
  rw [Word.execute_machine]
  exact tree.correct slots depth limit s.machine a.frames h.frameBase hfit hd hregs

#print axioms Tree.register_frame
#print axioms Tree.memory_frame
#print axioms Tree.correct
#print axioms Tree.source_eval
#print axioms Tree.encoded
end Expression
end Validator.Lower.FragmentV1
