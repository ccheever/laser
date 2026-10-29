import SShape.Split.Control.Memory
import SClean.ReservedPath

/-! [inferred] Non-storing local segments preserve both real data bytes and
initialized saved-link words. Link-register origins are supplied by actual
scalar/call/return semantics, not by byte equality.
-- @ref LLP 0002.003#34-producers — compose local actual-ISA heap facts.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def nonStoring : Instr → Bool
  | .memory false .. | .pair false .. => false
  | _ => true

 theorem nonStoring_stores (instruction : Instr) (checked : nonStoring instruction = true) (state : Arm64.State) :
    Arm64.Conformance.stores instruction state = [] := by
  cases instruction with
  | memory load size rt rn mode => cases load <;> first | rfl | contradiction
  | pair load width rt rt2 rn mode => cases load <;> first | rfl | contradiction
  | _ => rfl

 theorem nonStoring_frame (instructions : List Instr) (source : FragmentV1Machine.State)
    (checked : ∀ instruction ∈ instructions, nonStoring instruction = true) :
    ∀ address, (Word.execute instructions source).machine.mem address = source.machine.mem address ∧
      (Word.execute instructions source).initialized address = source.initialized address := by
  induction instructions generalizing source with
  | nil => intro address; exact ⟨rfl,rfl⟩
  | cons instruction rest ih =>
    have first := SPromote.MemoryFrame.no_stores (fun _ => True) instruction source
      (nonStoring_stores instruction (checked instruction (List.mem_cons_self ..)) source.machine)
    have tail := ih (Word.exec instruction source) (fun next member => checked next (List.mem_cons_of_mem instruction member))
    intro address
    exact ⟨(tail address).1.trans (first address trivial).1,(tail address).2.trans (first address trivial).2⟩

 theorem heap_advance (run : Run) (source target : FragmentV1Machine.State) (heap : Heap run source target)
    (left right : List Instr) (sourceLocated : Word.Located STune.tunedImage left source)
    (targetLocated : Word.Located shapedImage right target)
    (bytes : BytesEqual (readByte run.a) (Word.execute left source) (Word.execute right target))
    (link : ReturnOrigin run ((Word.execute left source).machine.x 30) ((Word.execute right target).machine.x 30))
    (words : STune.Split.Control.LinkWords run.a.frames (ReturnOrigin run) (Word.execute left source) (Word.execute right target)) :
    Heap run (Word.execute left source) (Word.execute right target) := by
  have leftReserved := SClean.ReservedPath.execute left source (fun instruction member =>
    STune.tuned_placement.2.2.2.2.2.2.2.2.2.2.1 instruction (Word.located_member _ _ _ sourceLocated instruction member))
  have rightReserved := SClean.ReservedPath.execute right target (fun instruction member =>
    shaped_placement.2.2.2.2.2.2.2.2.2.2.1 instruction (Word.located_member _ _ _ targetLocated instruction member))
  exact ⟨(Word.execute_entry _ _).trans heap.sourceEntry,(Word.execute_entry _ _).trans heap.targetEntry,
    leftReserved.2.1.trans heap.sourceBase,rightReserved.2.1.trans heap.targetBase,
    leftReserved.1.trans (heap.stack.trans rightReserved.1.symm),bytes,link,words⟩

 theorem no_stores_heap (run : Run) (source target : FragmentV1Machine.State) (heap : Heap run source target)
    (left right : List Instr) (sourceLocated : Word.Located STune.tunedImage left source)
    (targetLocated : Word.Located shapedImage right target)
    (leftFree : ∀ instruction ∈ left, nonStoring instruction = true)
    (rightFree : ∀ instruction ∈ right, nonStoring instruction = true)
    (link : ReturnOrigin run ((Word.execute left source).machine.x 30) ((Word.execute right target).machine.x 30)) :
    Heap run (Word.execute left source) (Word.execute right target) := by
  have leftFrame := nonStoring_frame left source leftFree
  have rightFrame := nonStoring_frame right target rightFree
  apply heap_advance run source target heap left right sourceLocated targetLocated ?_ link ?_
  · intro address member
    exact (leftFrame address).1.trans ((heap.bytes address member).trans (rightFrame address).1.symm)
  · apply STune.Split.Control.link_words_frame _ _ source target _ _ heap.words
    · intro offset _member byte _bound
      exact leftFrame _
    · intro offset _member byte _bound
      exact (rightFrame _).1

end SShape.Split.Control
