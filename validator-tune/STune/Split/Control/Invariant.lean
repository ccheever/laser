import STune.Split.Control.Meaning
import STune.Split.Control.Bytes
import STune.Split.Control.Links
import STune.Split.Control.Reserved
import STune.Split.Control.ControlPC

/-!
[inferred] Data memory and code origins are separate components. In
particular the relation never equates compacted return-address payloads.
-- @ref LLP 0002.003#34-producers — carry an actual-state invariant through checked recipes.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] proposal bundle SClean.bundle SPromote.Context.proposal

def host (run : Run) : Addr := run.target.entry.machine.x 30

def ReturnOrigin (run : Run) (left right : Addr) : Prop :=
  (left = host run ∧ right = host run) ∨ ∃ call, call < 6027 ∧
    (∃ off, source call = .branch true off) ∧
    left = run.a.imageBase+BitVec.ofNat 64 (4*(call+1)) ∧
    right = run.a.imageBase+BitVec.ofNat 64 (4*point (call+1))

structure Heap (run : Run) (source target : FragmentV1Machine.State) : Prop where
  sourceEntry : source.entry = (Reference.state run.a run.target).entry
  targetEntry : target.entry = run.target.entry
  sourceBase : source.machine.x 6 = run.a.frames
  targetBase : target.machine.x 6 = run.a.frames
  stack : source.machine.sp = target.machine.sp
  bytes : BytesEqual (readByte run.a) source target
  link : ReturnOrigin run (source.machine.x 30) (target.machine.x 30)
  words : LinkWords run.a.frames (ReturnOrigin run) source target

def PCs (run : Run) (index : Nat) (source target : FragmentV1Machine.State) : Prop :=
  source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*index) ∧
    target.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*point index)

structure RowInvariant (run : Run) (cursor : Cursor) (source target : FragmentV1Machine.State) where
  heap : Heap run source target
  pcs : PCs run cursor.index source target
  meaning : Meaning cursor source target

def Active (run : Run) (source target : FragmentV1Machine.State) : Prop :=
  ∃ cursor : Cursor, Nonempty (RowInvariant run cursor source target)

def Finished (run : Run) (source target : FragmentV1Machine.State) : Prop :=
  source.machine.pc = host run ∧ target.machine.pc = host run

theorem initial_heap (run : Run) : Heap run (Reference.state run.a run.target) run.target := by
  have link : run.target.machine.x 30 = host run := by
    unfold host
    rw [run.entry.canonical]
    rfl
  exact ⟨rfl,rfl,run.machine.2.2.2.2.2.2.2.2,run.machine.2.2.2.2.2.2.2.2,rfl,
    initial_read_bytes run,Or.inl ⟨link,link⟩,initial_link_words run _⟩

theorem heap_advance (run : Run) (index : Nat) (bound : index < 6027)
    (source target : FragmentV1Machine.State) (heap : Heap run source target)
    (bytes : BytesEqual (readByte run.a) (Word.exec (Certificate.source index) source) (optional (selected index) target))
    (link : ReturnOrigin run ((Word.exec (Certificate.source index) source).machine.x 30)
      ((optional (selected index) target).machine.x 30))
    (words : LinkWords run.a.frames (ReturnOrigin run)
      (Word.exec (Certificate.source index) source) (optional (selected index) target)) :
    Heap run (Word.exec (Certificate.source index) source) (optional (selected index) target) := by
  have left := source_reserved index bound source.machine
  refine ⟨heap.sourceEntry,?_,left.2.1.trans heap.sourceBase,?_,?_,bytes,link,words⟩
  · rw [optional_entry]
    exact heap.targetEntry
  · cases chosen : selected index with
    | none => exact heap.targetBase
    | some instruction => exact ((selected_reserved index bound instruction chosen target.machine).2.1).trans heap.targetBase
  · cases chosen : selected index with
    | none => exact left.1.trans heap.stack
    | some instruction => exact left.1.trans (heap.stack.trans (selected_reserved index bound instruction chosen target.machine).1.symm)

end STune.Split.Control
