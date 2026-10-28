import SPromote.Pointers
import SPromote.MemoryMachine
import SPromote.AdrBoundary

/-!
[inferred] Shared execution laws for the frame-origin checker. Origin tags
denote actual frame-relative addresses, independently of home promotion.
-- @ref LLP 0002.003#118-s4-the-route — give pointer transfer rules their actual encoded semantics.
-/
namespace SPromote.PointerSound
open Validator Showcase.FragmentV1 Lower.FragmentV1 Placement Pointers
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def After (frame : Addr) (facts : Facts) (rule : Rule) (state : Arm64.State) (instruction : Arm64.Instr) : Prop :=
  LinksSound.Describes (fun offset => frame+BitVec.ofNat 64 offset) (rule.after facts)
    (WordView.view 3238 frame (Arm64.exec instruction state))

theorem kill_write (values : Nat → Addr) (known : Nat → Option Nat) (store : Nat → Addr)
    (destination : Nat) (word : Addr) (holds : LinksSound.Describes values known store) :
    LinksSound.Describes values (fun q => if q = destination then none else known q) (write store destination word) := by
  intro location tag found
  by_cases equal : location = destination
  · simp only [equal,↓reduceIte] at found
    contradiction
  · rw [write_other _ _ _ _ equal]
    exact holds location tag (by simpa only [equal,↓reduceIte] using found)

theorem copy (frame : Addr) (facts : Facts) (state : Arm64.State) (operation : CopyMachine.Copy 3238)
    (base : state.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64) (holds : Holds frame facts state) :
    After frame facts (.copy operation) state operation.instruction := by
  unfold After
  rw [CopyMachine.view_copy frame 3238 state operation base nowrap]
  exact LinksSound.copy_describes _ _ _ operation.pair.1 operation.pair.2 holds

theorem pure (frame : Addr) (facts : Facts) (state : Arm64.State) (effects : Static.Effects)
    (instruction : Arm64.Instr) (eligible : PureSound.supported instruction = true)
    (shape : Static.effects instruction = some effects) (holds : Holds frame facts state) :
    After frame facts (.pure effects) state instruction := by
  intro location tag found
  change (if location ∈ effects.definitions then none else Abstract.lookup location facts.known) = some tag at found
  split at found
  · contradiction
  · rename_i absent
    rw [ScalarFrame.view_frame 3238 frame instruction effects shape eligible state location absent]
    exact holds location tag found

theorem control (frame : Addr) (facts : Facts) (state : Arm64.State) (instruction : Arm64.Instr)
    (eligible : ControlFrame.supported instruction = true) (holds : Holds frame facts state) :
    After frame facts .control state instruction := by
  intro location tag found
  change (if location = 30 then none else Abstract.lookup location facts.known) = some tag at found
  split at found
  · contradiction
  · rename_i ordinary
    have old := holds location tag found
    cases instruction with
    | branch link offset =>
      rw [ControlFrame.branch_view 3238 frame state link offset location ordinary]
      exact old
    | branchCond condition offset => exact old
    | compareBranch width nonzero register offset => exact old
    | testBranch nonzero register bit offset => exact old
    | branchReg register returned => exact old
    | _ => simp [ControlFrame.supported] at eligible

theorem generate (frame : Addr) (facts : Facts) (constants : Abstract.Facts) (state : Arm64.State)
    (destination input : Fin 31) (literal : Nat) (base : state.x 6 = frame)
    (constant : Abstract.constant constants (Recipe.reg input) = some (BitVec.ofNat 64 literal))
    (constantsHold : AbstractSound.Holds constants state) (holds : Holds frame facts state) :
    After frame facts (.generate destination input literal) state (Recipe.add destination 6 input) := by
  have read := AbstractSound.constant_sound constants state constantsHold (Recipe.reg input) (BitVec.ofNat 64 literal) constant
  have value : state.x input = BitVec.ofNat 64 literal := by simpa only [Recipe.read_reg] using read
  unfold After
  rw [Recipe.add_correct,WordView.pc,WordView.write_register,base,value]
  exact LinksSound.write_describes _ _ _ destination.val literal _ rfl holds

theorem adr (frame : Addr) (facts : Facts) (state : Arm64.State) (destination : Fin 31) (offset : Addr)
    (holds : Holds frame facts state) :
    After frame facts (.adr destination offset) state (.adr false (Recipe.reg destination) offset) := by
  unfold After
  rw [AdrBoundary.view]
  exact kill_write _ _ _ destination.val (state.pc+offset) holds

theorem load (frame : Addr) (facts : Facts) (state : Arm64.State) (size : Arm64.Size)
    (destination base : Fin 31) (offset : Addr) (scalar : size ≠ .q) (holds : Holds frame facts state) :
    After frame facts (.load size destination base offset) state
      (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) := by
  unfold After
  rw [MemoryMachine.scalar_load_view frame 3238 state size destination base offset scalar]
  exact kill_write _ _ _ destination.val _ holds

#print axioms copy
#print axioms generate
#print axioms load
end SPromote.PointerSound
