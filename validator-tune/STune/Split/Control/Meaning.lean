import STune.Split.Control.Initial
import STune.Split.Control.Cursor
import STune.Split.Control.MemoryOps

/-!
[inferred] A block valuation is fixed from its real source entry. Fresh load
names denote reads in the deterministic linear source prefix. This avoids
changing old valuations while preserving actual memory obligations.
-- @ref LLP 0002.003#34-producers — give block-local fresh names a concrete source execution meaning.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] proposal bundle SClean.bundle

def linearPrefix (block : Block) (offset : Nat) (start : FragmentV1Machine.State) : FragmentV1Machine.State :=
  ((List.range (block.stop-block.start)).take offset).foldl
    (fun state offset => Word.exec (source (block.start+offset)) state) start

theorem linear_zero (block : Block) (start : FragmentV1Machine.State) : linearPrefix block 0 start = start := rfl

theorem linear_next (block : Block) (offset : Nat) (inside : offset < block.stop-block.start)
    (start : FragmentV1Machine.State) :
    linearPrefix block (offset+1) start = Word.exec (source (block.start+offset)) (linearPrefix block offset start) := by
  unfold linearPrefix
  rw [List.take_succ_eq_append_getElem (by simpa using inside),List.foldl_append]
  simp only [List.getElem_range,List.foldl_cons,List.foldl_nil]

def freshValue (block : Block) (start : FragmentV1Machine.State) (symbol : Variable) : Addr :=
  let state := linearPrefix block (symbol.index-block.start) start
  if symbol.kind = 2 then
    match source symbol.index with
    | .memory true size _ rn mode => (state.machine.mem.readLE (Arm64.address state.machine rn mode).1 size.bytes).setWidth 64
    | _ => 0
  else if symbol.kind = 4 then
    match source symbol.index with
    | .adr false _ off => state.machine.pc+off
    | _ => 0
  else 0

def blockEnvironment (block : Block) (left right : FragmentV1Machine.State) : Variable → Addr :=
  entryEnvironment left.entry.input.imageBase left.machine right.machine (freshValue block left)

structure Meaning (cursor : Cursor) (source target : FragmentV1Machine.State) where
  left : FragmentV1Machine.State
  right : FragmentV1Machine.State
  prefixRun : source = linearPrefix cursor.block cursor.offset left
  sourceData : DataHolds cursor.before.source (blockEnvironment cursor.block left right) source.machine
  targetData : DataHolds cursor.before.target (blockEnvironment cursor.block left right) target.machine

def Meaning.environment {cursor source target} (meaning : Meaning cursor source target) : Variable → Addr :=
  blockEnvironment cursor.block meaning.left meaning.right

theorem Meaning.load_value {cursor source target} (meaning : Meaning cursor source target)
    (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (actual : Certificate.source cursor.index = .memory true size rt rn mode) :
    (atom 2 cursor.index 0).eval meaning.environment =
      (source.machine.mem.readLE (Arm64.address source.machine rn mode).1 size.bytes).setWidth 64 := by
  change freshValue cursor.block meaning.left ⟨2,cursor.index,0⟩ = _
  unfold freshValue
  rw [actual]
  have offset : cursor.index-cursor.block.start = cursor.offset := by
    change cursor.block.start+cursor.offset-cursor.block.start = cursor.offset
    omega
  simp only [↓reduceIte,offset,←meaning.prefixRun]

theorem load_fixed_data (values : Nat → Term) (environment : Variable → Addr) (state : Arm64.State)
    (holds : DataHolds values environment state) (index : Nat) (size : Arm64.Size) (rt rn : Fin 31) (mode : Address)
    (plain : plainMode mode) (scalar : size ≠ .q)
    (value : rt.val ≠ 30 → (atom 2 index 0).eval environment =
      (state.mem.readLE (Arm64.address state (Recipe.reg rn) mode).1 size.bytes).setWidth 64) :
    DataHolds (update values rt.val (atom 2 index 0)) environment
      (Arm64.exec (.memory true size (Recipe.reg rt) (Recipe.reg rn) mode) state) := by
  intro q valid
  rw [memory_load_view state size rt rn mode plain scalar q valid.1]
  unfold update
  by_cases hit : q = rt.val
  · subst q
    simp only [↓reduceIte]
    exact value valid.2
  · simp only [hit,↓reduceIte]
    exact holds q valid

#print axioms Meaning.load_value
end STune.Split.Control
