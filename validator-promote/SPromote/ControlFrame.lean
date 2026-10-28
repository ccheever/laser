import SPromote.Control
import SPromote.ContextPure

/-!
[inferred] Relocated control instructions preserve the live data store. Calls
write only LR, which is related by origin facts instead of scalar equality.
-- @ref LLP 0002.003#118-s4-the-route — keep data placement and executable control correspondence separate.
-/
namespace SPromote.ControlFrame
open Validator Showcase.FragmentV1 Lower.FragmentV1 Placement
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def supported : Arm64.Instr → Bool
  | .branch .. | .branchCond .. | .compareBranch .. | .testBranch .. | .branchReg .. => true
  | _ => false

theorem branch_view (words : Nat) (base : Addr) (state : Arm64.State)
    (link : Bool) (offset : Addr) (location : Nat) (ordinary : location ≠ 30) :
    WordView.view words base (Arm64.exec (.branch link offset) state) location =
      WordView.view words base state location := by
  cases link with
  | false => rfl
  | true =>
    change WordView.view words base {state.writeX 30 (state.pc+4) with pc := state.pc+offset} location = _
    rw [WordView.pc,show (30 : Arm64.Reg) = Recipe.reg 30 from rfl,WordView.write_register]
    simpa only [show (30 : Fin 31).val = 30 from rfl] using write_other _ 30 location (state.pc+4) ordinary

theorem control_view (words : Nat) (base : Addr) (state : Arm64.State)
    (instruction : Arm64.Instr) (eligible : supported instruction = true)
    (index next location : Nat) (ordinary : location ≠ 30) :
    WordView.view words base (Arm64.exec (TargetCheck.relocated index next instruction) state) location =
      WordView.view words base state location := by
  cases instruction with
  | branch link offset => exact branch_view words base state link _ location ordinary
  | branchCond condition offset => rfl
  | compareBranch width nonzero register offset => rfl
  | testBranch nonzero register bit offset => rfl
  | branchReg register returned => rfl
  | _ => simp [supported] at eligible

theorem control_related (words : Nat) (base : Addr) (plan : Nat → Nat)
    (before after : List Nat) (source target : Arm64.State) (instruction : Arm64.Instr)
    (eligible : supported instruction = true) (index next : Nat)
    (sourceNotLink : ∀ q ∈ after, q ≠ 30) (targetNotLink : ∀ q ∈ after, plan q ≠ 30)
    (subset : ∀ q ∈ after, q ∈ before)
    (related : Related plan before (WordView.view words base source) (WordView.view words base target)) :
    Related plan after (WordView.view words base (Arm64.exec instruction source))
      (WordView.view words base (Arm64.exec (TargetCheck.relocated index next instruction) target)) := by
  intro q member
  rw [control_view words base target instruction eligible index next (plan q) (targetNotLink q member)]
  have sourceFrame : WordView.view words base (Arm64.exec instruction source) q =
      WordView.view words base source q := by
    cases instruction with
    | branch link offset => exact branch_view words base source link offset q (sourceNotLink q member)
    | branchCond condition offset => rfl
    | compareBranch width nonzero register offset => rfl
    | testBranch nonzero register bit offset => rfl
    | branchReg register returned => rfl
    | _ => simp [supported] at eligible
  rw [sourceFrame]
  exact related q (subset q member)

theorem test_branch (source target : Arm64.State) (base : Addr)
    (index next : Nat) (nonzero : Bool) (register : Arm64.Reg) (bit : Nat) (offset : Addr)
    (read : source.readX register = target.readX register)
    (atPC : target.pc = base+BitVec.ofNat 64 (4*next)) :
    (Arm64.exec (TargetCheck.relocated index next (.testBranch nonzero register bit offset)) target).pc =
      if (source.readX register).getLsbD bit == nonzero then
        base+BitVec.ofNat 64 (TargetCheck.bytePoint (BitVec.ofNat 64 (4*index)+offset).toNat)
      else base+BitVec.ofNat 64 (4*(next+1)) := by
  simp only [TargetCheck.relocated,Arm64.exec,←read,atPC]
  split
  · exact Control.relative_target base index next offset
  · simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]

#print axioms control_related
#print axioms test_branch
end SPromote.ControlFrame
