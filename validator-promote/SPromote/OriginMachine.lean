import SPromote.OriginShape
import SPromote.ScalarFrame
import SPromote.CopyMachine
import SPromote.LinksSound

/-!
[inferred] Scalar data writes and call transfers preserve return-address
origins whenever their destinations are outside the checked pointer domain.
Pointer values on the two machines may differ throughout this argument.
-- @ref LLP 0002.003#118-s4-the-route — preserve relocation-aware LR origins through actual data instructions.
-/
namespace SPromote.OriginMachine
open Validator Showcase.FragmentV1 Lower.FragmentV1 Placement LinksSound
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem write_preserves (values : Nat → Addr) (known : Nat → Option Nat) (store : Nat → Addr)
    (destination : Nat) (word : Addr) (absent : known destination = none)
    (describes : Describes values known store) : Describes values known (write store destination word) := by
  intro location tag found
  have different : location ≠ destination := by
    intro same
    rw [same,absent] at found
    contradiction
  rw [write_other _ _ _ _ different]
  exact describes location tag found

theorem copy_preserves (values : Nat → Addr) (known : Nat → Option Nat) (store : Nat → Addr)
    (destination input : Nat) (absent : known destination = none)
    (describes : Describes values known store) : Describes values known (copy destination input store) :=
  write_preserves values known store destination _ absent describes

theorem sequence_preserves (values : Nat → Addr) (known : Nat → Option Nat) (store : Nat → Addr)
    (copies : List (Nat × Nat))
    (absent : ∀ pair ∈ copies, known pair.1 = none)
    (describes : Describes values known store) :
    Describes values known (Transfer.execute copies store) := by
  induction copies generalizing store with
  | nil => exact describes
  | cons head tail ih =>
    apply ih (copy head.1 head.2 store) (fun pair member => absent pair (by simp [member]))
    exact copy_preserves values known store head.1 head.2 (absent head (by simp)) describes

theorem unprotected_absent (facts : Links.Facts)
    (checked : facts.known.all (fun pair => OriginShape.allowed pair.1) = true)
    (location : Nat) (unprotected : OriginShape.allowed location = false) :
    Abstract.lookup location facts.known = none := by
  cases found : Abstract.lookup location facts.known with
  | none => rfl
  | some tag =>
    have member := AbstractSound.lookup_member location tag _ found
    have allowed := List.all_eq_true.mp checked (location,tag) member
    rw [unprotected] at allowed
    contradiction

theorem copy_sequence (values : Nat → Addr) (base : Addr) (facts : Links.Facts)
    (state : Arm64.State) (operations : List (CopyMachine.Copy 3238))
    (frameBase : state.x 6 = base) (nowrap : base.toNat+25904 ≤ 2^64)
    (baseSafe : ∀ operation ∈ operations, operation.baseSafe)
    (absent : ∀ operation ∈ operations, Abstract.lookup operation.pair.1 facts.known = none)
    (holds : Links.Holds values base facts state) :
    Links.Holds values base facts (Lower.execList (operations.map CopyMachine.Copy.instruction) state) := by
  unfold Links.Holds Links.view at holds ⊢
  rw [CopyMachine.execute_view base 3238 state operations frameBase nowrap baseSafe]
  apply sequence_preserves values (fun q => Abstract.lookup q facts.known) _ _ _ holds
  intro pair member
  obtain ⟨operation,operationMember,rfl⟩ := List.mem_map.mp member
  exact absent operation operationMember

theorem pure_unchanged (values : Nat → Addr) (base : Addr) (facts : Links.Facts)
    (instruction : Arm64.Instr) (summary : Static.Effects) (state : Arm64.State)
    (eligible : PureSound.supported instruction = true) (shape : Static.effects instruction = some summary)
    (noLink : 30 ∉ summary.definitions)
    (names : facts.known.all (fun pair => OriginShape.allowed pair.1) = true)
    (holds : Links.Holds values base facts state) :
    Links.Holds values base facts (Arm64.exec instruction state) := by
  intro location tag found
  have allowed := OriginShape.known_allowed facts names location tag found
  have absent : location ∉ summary.definitions := by
    intro writes
    rcases allowed with rfl | cell
    · exact noLink writes
    · have small := ScalarFrame.write_name instruction summary shape eligible location writes
      omega
  change WordView.view 3238 base (Arm64.exec instruction state) location = _
  rw [ScalarFrame.view_frame 3238 base instruction summary shape eligible state location absent]
  exact holds location tag found

theorem pure_after (facts : Links.Facts) (row : Context.Row) (instruction : Arm64.Instr)
    (eligible : PureSound.supported instruction = true) (location : Nat) :
    Links.after facts row instruction location = Abstract.lookup location facts.known := by
  cases instruction <;> simp only [PureSound.supported] at eligible <;> first | contradiction | rfl

#print axioms copy_sequence
#print axioms pure_unchanged
end SPromote.OriginMachine
