import SPromote.CopyMachine
import SPromote.Boundary

/-!
[inferred] Added saves are ordinary safe frame stores. Reloads require an
actual initialized backing word, which may be supplied by an earlier save.
The argument is monotone through the whole sequential transfer.
-- @ref LLP 0002.003#118-s4-the-route — retain initialized-read and public-memory guarantees for inserted instructions.
-/
namespace SPromote.CopySafety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def Needs (base : Addr) (state : FragmentV1Machine.State) : Copy words → Prop
  | .load _ slot => SlotInitialized state (base+BitVec.ofNat 64 (8*slot.val))
  | _ => True

theorem needs_monotone (base : Addr) (source target : FragmentV1Machine.State)
    (operation : Copy words)
    (monotone : ∀ address, source.initialized address = true → target.initialized address = true)
    (needed : Needs base source operation) : Needs base target operation := by
  cases operation with
  | store input slot => trivial
  | move destination input => trivial
  | load destination slot => exact fun byte bound => monotone _ (needed byte bound)

theorem copy_safe (p : Program) (a : EntryInput) (state : FragmentV1Machine.State)
    (operation : Copy words) (base : state.machine.x 6 = a.frames)
    (region : Recipe.frameRegion p a ∈ state.entry.regions)
    (nowrap : a.frames.toNat+p.entry.frameBytes ≤ 2^64)
    (extent : 8*words ≤ p.entry.frameBytes) (needed : Needs a.frames state operation) :
    ∀ event ∈ Lower.accesses operation.instruction state.machine, AccessAllowed state event := by
  cases operation with
  | store input slot =>
    exact Ghost.spill_safe p a state input (8*slot.val) base region nowrap
      (by have := slot.isLt; omega)
  | load destination slot =>
    exact Ghost.reload_safe p a state destination (8*slot.val) base region nowrap
      (by have := slot.isLt; omega) needed
  | move destination input => simp [Copy.instruction,Recipe.move,Lower.accesses]

theorem execute_safe (p : Program) (a : EntryInput) (state : FragmentV1Machine.State)
    (operations : List (Copy words)) (base : state.machine.x 6 = a.frames)
    (region : Recipe.frameRegion p a ∈ state.entry.regions)
    (nowrap : a.frames.toNat+p.entry.frameBytes ≤ 2^64)
    (extent : 8*words ≤ p.entry.frameBytes)
    (baseSafe : ∀ operation ∈ operations, operation.baseSafe)
    (needed : ∀ operation ∈ operations, Needs a.frames state operation) :
    Word.Safe (operations.map Copy.instruction) state := by
  induction operations generalizing state with
  | nil => trivial
  | cons head tail ih =>
    refine ⟨copy_safe p a state head base region nowrap extent (needed head (by simp)),?_⟩
    apply ih (Word.exec head.instruction state)
      ((copy_base state.machine head (baseSafe head (by simp))).trans base) region
      (fun operation member => baseSafe operation (by simp [member]))
    intro operation member
    apply needs_monotone a.frames state (Word.exec head.instruction state) operation
      (fun address initialized => by simp [Word.exec,initialized])
    exact needed operation (by simp [member])

theorem spill_sequence_initializes (base : Addr) (state : FragmentV1Machine.State)
    (operations : List (Copy words)) (input : Fin 31) (slot : Fin words)
    (baseSafe : ∀ operation ∈ operations, operation.baseSafe)
    (frameBase : state.machine.x 6 = base)
    (member : Copy.store input slot ∈ operations) :
    SlotInitialized (Word.execute (operations.map Copy.instruction) state)
      (base+BitVec.ofNat 64 (8*slot.val)) := by
  induction operations generalizing state with
  | nil => contradiction
  | cons head tail ih =>
    rcases List.mem_cons.mp member with same | member
    · subst head
      intro byte bound
      change (Word.execute (tail.map Copy.instruction)
        (Word.exec (Copy.store input slot).instruction state)).initialized _ = true
      apply Word.execute_initialized (tail.map Copy.instruction) (Word.exec (Copy.store input slot).instruction state)
      have initialized := Ghost.spill_initializes state input 6 (8*slot.val)
      simpa only [Copy.instruction,frameBase,show (Recipe.reg (6 : Fin 31)) = (6 : Arm64.Reg) from rfl] using initialized byte bound
    · apply ih (Word.exec head.instruction state)
        (fun operation member => baseSafe operation (by simp [member]))
        ((copy_base state.machine head (baseSafe head (by simp))).trans frameBase) member

#print axioms execute_safe
#print axioms spill_sequence_initializes
end SPromote.CopySafety
