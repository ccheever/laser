import Validator.Lower.FragmentV1.ExpressionPairs
import Validator.Lower.FragmentV1.Booleans

/-!
[inferred] Recursive Boolean trees include all scalar comparisons and actual
short-circuit paths. The static list retains both arms; the dynamic list omits
the unchosen RHS and branches across its full static size. Located/Safe remain
separate obligations for encoded execution, as in the arithmetic theorem.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — recursive Boolean evaluation retains short-circuit control.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
namespace Expression
open Recipe
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

inductive BooleanTree where
  | literal (value : Bool)
  | local (name : Name) (register : Fin 31) (value : Bool)
      (notScratch0 : register ≠ 0) (notScratch1 : register ≠ 1)
  | compare (width : Width) (sign : Signedness) (op : CompareOp) (lhs rhs : Tree width)
  | not (arg : BooleanTree)
  | short (shortTrue : Bool) (lhs rhs : BooleanTree)

def BooleanTree.value : BooleanTree → Bool
  | .literal b | .local _ _ b _ _ => b
  | .compare _ sign op lhs rhs => op.value sign lhs.value rhs.value
  | .not arg => !arg.value
  | .short shortTrue lhs rhs => if lhs.value == shortTrue then shortTrue else rhs.value

def BooleanTree.source : BooleanTree → Expr
  | .literal b => .lit (.bool b)
  | .local name .. => .local name
  | .compare _ sign op lhs rhs => .binary op.ir sign lhs.source rhs.source
  | .not arg => .boolNot arg.source
  | .short shortTrue lhs rhs =>
    if shortTrue then .orElse lhs.source rhs.source else .andThen lhs.source rhs.source

def BooleanTree.height : BooleanTree → Nat
  | .literal _ | .local .. => 0
  | .compare _ _ _ lhs rhs => max lhs.height rhs.height+1
  | .not arg => arg.height+1
  | .short _ lhs rhs => max lhs.height rhs.height+1

def BooleanTree.code (slots : Nat → Nat) (depth : Nat) : BooleanTree → List Arm64.Instr
  | .literal b => compactConstant 0 (valueBits (.bool b))
  | .local _ r .. => [move 0 r]
  | .compare width sign op lhs rhs => pairCode slots depth lhs rhs ++ comparisonCode width sign op
  | .not arg => arg.code slots (depth+1) ++ boolNotCode
  | .short shortTrue lhs rhs =>
    let right := rhs.code slots (depth+1)
    lhs.code slots (depth+1) ++ [boolBranch shortTrue (BitVec.ofNat 64 (4*(right.length+1)))] ++ right

def BooleanTree.path (slots : Nat → Nat) (depth : Nat) : BooleanTree → List Arm64.Instr
  | .literal b => compactConstant 0 (valueBits (.bool b))
  | .local _ r .. => [move 0 r]
  | .compare width sign op lhs rhs => pairCode slots depth lhs rhs ++ comparisonCode width sign op
  | .not arg => arg.path slots (depth+1) ++ boolNotCode
  | .short shortTrue lhs rhs =>
    lhs.path slots (depth+1) ++
      [boolBranch shortTrue (BitVec.ofNat 64 (4*((rhs.code slots (depth+1)).length+1)))] ++
      if lhs.value == shortTrue then [] else rhs.path slots (depth+1)

def BooleanTree.RegisterInputs (s : Arm64.State) : BooleanTree → Prop
  | .literal _ => True
  | .local _ r b _ _ => s.x r = valueBits (.bool b)
  | .compare _ _ _ lhs rhs => lhs.RegisterInputs s ∧ rhs.RegisterInputs s
  | .not arg => arg.RegisterInputs s
  | .short _ lhs rhs => lhs.RegisterInputs s ∧ rhs.RegisterInputs s

def BooleanTree.SourceInputs (f : Frame) (s : Showcase.FragmentV1.State) : BooleanTree → Prop
  | .literal _ => True
  | .local name _ b _ _ => f.read s name = .ok (.bool b)
  | .compare _ _ _ lhs rhs => lhs.SourceInputs f s ∧ rhs.SourceInputs f s
  | .not arg => arg.SourceInputs f s
  | .short _ lhs rhs => lhs.SourceInputs f s ∧ rhs.SourceInputs f s

theorem boolNotCode_other (s : Arm64.State) (q : Fin 31) (h0 : q ≠ 0) (h1 : q ≠ 1) :
    (Lower.execList boolNotCode s).x q = s.x q := by
  simp [boolNotCode, logical_correct, show Arm64.Logic.eor ≠ .ands by decide,
    write_reg_other, compactConstant_other, h0, h1]

theorem boolNotCode_mem (s : Arm64.State) : (Lower.execList boolNotCode s).mem = s.mem := by
  simp [boolNotCode, logical_correct, show Arm64.Logic.eor ≠ .ands by decide, compactConstant_mem]

theorem boolBranch_other (s : Arm64.State) (shortTrue : Bool) (offset : Addr) (q : Fin 31) :
    (Arm64.exec (boolBranch shortTrue offset) s).x q = s.x q := rfl

theorem boolBranch_mem (s : Arm64.State) (shortTrue : Bool) (offset : Addr) :
    (Arm64.exec (boolBranch shortTrue offset) s).mem = s.mem := rfl

theorem BooleanTree.register_frame (tree : BooleanTree) (slots : Nat → Nat) (depth : Nat)
    (s : Arm64.State) (q : Fin 31) (h0 : q ≠ 0) (h1 : q ≠ 1) :
    (Lower.execList (tree.path slots depth) s).x q = s.x q := by
  induction tree generalizing depth s with
  | literal b => exact compactConstant_other s 0 q _ h0
  | «local» name r b h0' h1' => simp [path, move_correct, write_reg_other, h0]
  | compare width sign op lhs rhs =>
    simp [path, comparisonCode_other, pairCode_register_frame, h0, h1]
  | not arg ih => simp [path, boolNotCode_other, h0, h1, ih]
  | short shortTrue lhs rhs il ir =>
    simp only [path, Lower.execList_append]
    split <;> simp [boolBranch_other, il, ir]

theorem BooleanTree.inputs_frame (tree : BooleanTree) (s t : Arm64.State)
    (h : tree.RegisterInputs s) (hf : ∀ r, r ≠ 0 → r ≠ 1 → t.x r = s.x r) :
    tree.RegisterInputs t := by
  induction tree with
  | literal _ => trivial
  | «local» name r b h0 h1 => exact (hf r h0 h1).trans h
  | compare width sign op lhs rhs =>
    exact ⟨lhs.inputs_frame s t h.1 hf, rhs.inputs_frame s t h.2 hf⟩
  | not arg ih => exact ih h
  | short shortTrue lhs rhs il ir => exact ⟨il h.1, ir h.2⟩

theorem BooleanTree.memory_frame (tree : BooleanTree) (slots : Nat → Nat) (depth limit : Nat)
    (s : Arm64.State) (base addr : Addr) (hb : s.x 6 = base)
    (hfit : depth+tree.height < limit) (ho : Outside base slots depth limit addr) :
    (Lower.execList (tree.path slots depth) s).mem addr = s.mem addr := by
  induction tree generalizing depth s with
  | literal b => rw [path, compactConstant_mem]
  | «local» name r b h0 h1 => simp [path, move_correct]
  | compare width sign op lhs rhs =>
    rw [path, Lower.execList_append, comparisonCode_mem]
    exact pairCode_memory_frame lhs rhs slots depth limit s base addr hb
      (by simp [height] at hfit; omega) (by simp [height] at hfit; omega) ho
  | not arg ih =>
    rw [path, Lower.execList_append, boolNotCode_mem]
    exact ih (depth+1) s hb (by simp [height] at hfit; omega)
      (fun k hk hkl j hj => ho k (by omega) hkl j hj)
  | short shortTrue lhs rhs il ir =>
    let first := Lower.execList (lhs.path slots (depth+1)) s
    let branch := boolBranch shortTrue (BitVec.ofNat 64 (4*((rhs.code slots (depth+1)).length+1)))
    have hl : first.mem addr = s.mem addr := il (depth+1) s hb
      (by simp [height] at hfit; omega) (fun k hk hkl j hj => ho k (by omega) hkl j hj)
    have hbase : (Arm64.exec branch first).x 6 = base :=
      (lhs.register_frame slots (depth+1) s 6 (by decide) (by decide)).trans hb
    simp only [path, Lower.execList_append, Lower.execList_cons, Lower.execList_nil]
    split
    · exact hl
    · exact (ir (depth+1) (Arm64.exec branch first) hbase
        (by simp [height] at hfit; omega) (fun k hk hkl j hj => ho k (by omega) hkl j hj)).trans hl

theorem BooleanTree.correct (tree : BooleanTree) (slots : Nat → Nat) (depth limit : Nat)
    (s : Arm64.State) (base : Addr) (hb : s.x 6 = base)
    (hfit : depth+tree.height < limit) (hd : SlotsDisjoint base slots limit)
    (hinputs : tree.RegisterInputs s) :
    (Lower.execList (tree.path slots depth) s).x 0 = valueBits (.bool tree.value) := by
  induction tree generalizing depth s with
  | literal b => exact compactConstant_value s 0 _
  | «local» name r b h0 h1 => simpa [path, value, RegisterInputs, move_correct] using hinputs
  | compare width sign op lhs rhs =>
    exact compare_trees lhs rhs slots depth limit s base sign op hb
      (by simp [height] at hfit; omega) (by simp [height] at hfit; omega) hd hinputs.1 hinputs.2
  | not arg ih =>
    rw [path, Lower.execList_append, boolNotCode_value _ _
      (ih (depth+1) s hb (by simp [height] at hfit; omega) hinputs)]
    rfl
  | short shortTrue lhs rhs il ir =>
    let first := Lower.execList (lhs.path slots (depth+1)) s
    let branch := boolBranch shortTrue (BitVec.ofNat 64 (4*((rhs.code slots (depth+1)).length+1)))
    have hl : first.x 0 = valueBits (.bool lhs.value) :=
      il (depth+1) s hb (by simp [height] at hfit; omega) hinputs.1
    have hbase : (Arm64.exec branch first).x 6 = base :=
      (lhs.register_frame slots (depth+1) s 6 (by decide) (by decide)).trans hb
    have hrinputs : rhs.RegisterInputs (Arm64.exec branch first) :=
      rhs.inputs_frame s _ hinputs.2 (fun r h0 h1 => lhs.register_frame slots (depth+1) s r h0 h1)
    simp only [path, Lower.execList_append, Lower.execList_cons, Lower.execList_nil, value]
    split
    · rename_i heq
      have hv : lhs.value = shortTrue := by simpa using heq
      simpa only [Lower.execList_nil, boolBranch_value, hv] using hl
    · exact ir (depth+1) (Arm64.exec branch first) hbase
        (by simp [height] at hfit; omega) hrinputs

theorem BooleanTree.source_eval (tree : BooleanTree) (f : Frame) (s : Showcase.FragmentV1.State)
    (hinputs : tree.SourceInputs f s) :
    Showcase.FragmentV1.eval f s tree.source = .ok (.bool tree.value) := by
  induction tree with
  | literal b => rfl
  | «local» name r b h0 h1 => exact hinputs
  | compare width sign op lhs rhs => exact compare_source lhs rhs f s sign op hinputs.1 hinputs.2
  | not arg ih =>
    simp [source, value, Showcase.FragmentV1.eval, ih hinputs, Value.asBool, pure, bind,
      Except.bind, Except.pure]
  | short shortTrue lhs rhs il ir =>
    have hl := il hinputs.1
    have hr := ir hinputs.2
    cases shortTrue <;> cases hv : lhs.value
    all_goals simp [source, value, hv]
    · exact andThen_false f s _ _ (by simpa only [hv] using hl)
    · exact andThen_true f s _ _ _ (by simpa only [hv] using hl) hr
    · exact orElse_false f s _ _ _ (by simpa only [hv] using hl) hr
    · exact orElse_true f s _ _ (by simpa only [hv] using hl)

theorem BooleanTree.encoded (tree : BooleanTree) (slots : Nat → Nat) (depth limit : Nat)
    (p : Program) (image : Image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (hp : ImagePlacement p image) (h : StateRel p image a ir s)
    (hfit : depth+tree.height < limit) (hd : SlotsDisjoint a.frames slots limit)
    (hregs : tree.RegisterInputs s.machine) (hir : tree.SourceInputs ir.frame ir.state)
    (hl : Word.Located image (tree.path slots depth) s)
    (hs : Word.Safe (tree.path slots depth) s) :
    ∃ t, FragmentV1Machine.run (tree.path slots depth).length s = some t ∧
      Showcase.FragmentV1.eval ir.frame ir.state tree.source = .ok (.bool tree.value) ∧
      t.machine.x 0 = valueBits (.bool tree.value) ∧
      image.machine.dataSafe a (tree.path slots depth).length s ∧
      image.machine.fetchedPCsValid (tree.path slots depth).length s := by
  have hn : a.imageBase.toNat+4*image.words.length ≤ 2^64 := by
    rw [← h.extent]
    exact h.artifactEntry.noWrap
  have hsnap := h.snapshot.1
  have hf := Word.path_fetched p image (tree.path slots depth) s hp
    (by simpa only [hsnap] using h.placed)
    (Word.compatibleRegions_of_stateRel p image a ir s h)
    (by rw [hsnap]; exact h.snapshot.2)
    (by simpa only [hsnap] using h.artifactEntry.aligned)
    (by simpa only [hsnap] using hn) (by simpa only [hsnap] using h.extent) hl hs
  refine ⟨Word.execute (tree.path slots depth) s, Word.run_of_decodes _ _ hf.1,
    tree.source_eval ir.frame ir.state hir, ?_, Word.dataSafe _ _ hsnap hf.1 hs,
    Word.fetchedPCsValid image.toArtifact _ _ hf.1 hf.2⟩
  rw [Word.execute_machine]
  exact tree.correct slots depth limit s.machine a.frames h.frameBase hfit hd hregs

#print axioms BooleanTree.register_frame
#print axioms BooleanTree.correct
#print axioms BooleanTree.source_eval
#print axioms BooleanTree.memory_frame
#print axioms BooleanTree.encoded
end Expression
end Validator.Lower.FragmentV1
