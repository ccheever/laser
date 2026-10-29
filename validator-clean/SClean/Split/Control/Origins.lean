import SClean.Split.Control.Routes
import SClean.Split.Control.Relocated
import SClean.ClassifiedOrigins
import SClean.ControlRows
import SPromote.PrivateOrigins

/-!
[inferred] Local origin rules describe the actual post-row machine before
the checked edge drops facts. In particular calls and saved-link copies
retain different source/target numerical addresses.
-- @ref LLP 0002.003#34-producers — carry actual saved return origins through control's independent graph proof.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Demand.proposal Links.proposal SPromote.Context.proposal

theorem noncall_view (frame : Addr) (instruction : Arm64.Instr) (control : ControlRows.NonCall instruction)
    (state : Arm64.State) (q : Nat) :
    SPromote.WordView.view 3238 frame (Arm64.exec instruction state) q = SPromote.WordView.view 3238 frame state q := by
  cases control <;> rfl

theorem noncall_after (facts : Links.Facts) (row : Demand.Row) (instruction : Arm64.Instr)
    (control : ControlRows.NonCall instruction) (q : Nat) :
    Links.after facts row instruction q = SPromote.Abstract.lookup q facts.known := by
  cases control <;> rfl

theorem noncall_origins (run : Run) (context index : Nat) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (origins : Origins run context index sources target)
    (row : Demand.Row) (instruction : Arm64.Instr) (targetInstruction : Option Arm64.Instr)
    (sourceControl : ControlRows.NonCall instruction)
    (targetControl : ∀ candidate ∈ targetInstruction.toList, ControlRows.NonCall candidate) :
    AfterOrigins run (Links.atRow context index) row instruction
      (fun placement => Word.exec instruction (sources placement)) (optional targetInstruction target) := by
  constructor
  · intro placement q tag known
    rw [noncall_after _ row instruction sourceControl] at known
    change SPromote.WordView.view 3238 run.a.frames (Arm64.exec instruction (sources placement).machine) q = _
    rw [noncall_view _ instruction sourceControl]
    exact origins.source placement q tag known
  · intro q tag known
    rw [noncall_after _ row instruction sourceControl] at known
    cases targetInstruction with
    | none => exact origins.target q tag known
    | some candidate =>
      change SPromote.WordView.view 3238 run.a.frames (Arm64.exec candidate target.machine) q = _
      rw [noncall_view _ candidate (targetControl candidate (List.mem_singleton_self _))]
      exact origins.target q tag known

theorem call_origins (run : Run) (context index : Nat) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (origins : Origins run context index sources target)
    (row : Demand.Row) (rowIndex : row.index = index) (bound : index < 8985)
    (pc : PCs run index sources target) (offset : Addr)
    (source : Position.source index = .branch true offset) :
    AfterOrigins run (Links.atRow context index) row (.branch true offset)
      (fun placement => Word.exec (.branch true offset) (sources placement)) (optional (selected index) target) := by
  have selectedEq := selected_branch index bound true offset source
  constructor
  · intro placement
    apply LinksSound.call _ run.a.frames _ row (sources placement).machine offset (origins.source placement)
    rw [rowIndex]
    exact ControlExecution.source_link _ _ (sources placement).machine index (pc.1 placement)
  · rw [selectedEq.2]
    apply LinksSound.call _ run.a.frames _ row target.machine (Position.displacement index offset) origins.target
    rw [rowIndex]
    exact ControlExecution.target_link _ _ target.machine index bound selectedEq.1 pc.2

theorem saved_load_origins (run : Run) (context index : Nat) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (heap : Heap run sources target)
    (origins : Origins run context index sources target) (row : Demand.Row) (slot : Fin 3238) :
    AfterOrigins run (Links.atRow context index) row (.memory true .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val))))
      (fun placement => Word.exec (.memory true .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) (sources placement))
      (Word.exec (.memory true .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) target) := by
  exact ⟨fun placement => LinksSound.load _ run.a.frames _ row (sources placement).machine slot
    (origins.source placement) (heap.sourceBase placement),
    LinksSound.load _ run.a.frames _ row target.machine slot origins.target heap.targetBase⟩

theorem saved_store_origins (run : Run) (context index : Nat) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (heap : Heap run sources target)
    (origins : Origins run context index sources target) (row : Demand.Row) (slot : Fin 3238) :
    AfterOrigins run (Links.atRow context index) row (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val))))
      (fun placement => Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) (sources placement))
      (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) target) := by
  have nowrap := run.entry.frameNoWrap
  change run.a.frames.toNat+25904 ≤ 2^64 at nowrap
  exact ⟨fun placement => LinksSound.store _ run.a.frames _ row (sources placement).machine slot
    (origins.source placement) (heap.sourceBase placement) nowrap,
    LinksSound.store _ run.a.frames _ row target.machine slot origins.target heap.targetBase nowrap⟩

theorem data_load_origins (run : Run) (context index : Nat) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (origins : Origins run context index sources target)
    (row : Demand.Row) (size : Arm64.Size) (destination base : Fin 31) (offset : Addr)
    (scalar : size ≠ .q) (ordinary : destination.val ≠ 30)
    (names : (Links.atRow context index).known.all (fun pair => SPromote.OriginShape.allowed pair.1) = true)
    (retained : Bool) :
    AfterOrigins run (Links.atRow context index) row (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset))
      (fun placement => Word.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) (sources placement))
      (optional (if retained then some (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) else none) target) := by
  have after : ∀ q, Links.after (Links.atRow context index) row
      (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) q =
      SPromote.Abstract.lookup q (Links.atRow context index).known := by
    intro q
    rw [LinksSound.after]
    exact SPromote.OriginMemory.after _ _ true size destination base offset ordinary q
  constructor
  · intro placement q tag known
    rw [after q] at known
    exact SPromote.OriginMemory.load _ run.a.frames _ (sources placement).machine size destination base offset scalar ordinary names
      (origins.source placement) q tag known
  · intro q tag known
    rw [after q] at known
    cases retained with
    | false => exact origins.target q tag known
    | true => exact SPromote.OriginMemory.load _ run.a.frames _ target.machine size destination base offset scalar ordinary names origins.target q tag known

#print axioms call_origins
#print axioms saved_store_origins
#print axioms data_load_origins
end SClean.Split.Control
