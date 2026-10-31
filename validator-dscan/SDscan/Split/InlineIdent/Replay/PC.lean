import SDscan.Split.InlineIdent.Replay.Hardware
import SShape.Split.Control.Address

/-! [inferred] Actual unchanged control decisions depend only on checked physical inputs.
-- @ref LLP 0002.003#34-producers — preserve fetched PCs through the same flags and branch-register values.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem replay_notcall_hardware (instruction : Instr) (notcall : scalarIsCall instruction = false) :
    SShape.Split.Values.hardwareEffects instruction = STune.Checker.effects instruction := by
  cases instruction <;> first | rfl | skip
  rename_i link offset
  cases link <;> first | rfl | contradiction

theorem replay_static_inputs (number : Nat) (facts : ReplayFacts number) (instruction : Instr)
    (summary : SPromote.Static.Effects) (helper : (replayRow number).index ≠ 1832)
    (inlineSite : (replayRow number).index ≠ 3360) (actual : sourceInstruction (replayRow number).index = instruction)
    (notcall : scalarIsCall instruction = false) (raw : SPromote.Static.effects instruction = some summary)
    (source target : Arm64.State) (live : ReplayLive (replayRow number).live source target) :
    SPromote.PureSound.EqualInputs summary.uses source target := by
  have hardware : SShape.Split.Values.hardwareEffects instruction =
      some (summary.uses.filter (· < 34),summary.definitions.filter (· < 34)) := by
    rw [replay_notcall_hardware instruction notcall]
    simp only [STune.Checker.effects,raw,Bind.bind,Option.bind_some,Pure.pure]
  have needed (key : Nat) (small : key < 34) (member : key ∈ summary.uses) :
      (replayRow number).live.testBit key = true :=
    replay_hardware_input number facts instruction _ _ helper inlineSite actual hardware key
      (List.mem_filter.mpr ⟨member,decide_eq_true small⟩)
  refine ⟨?_,?_⟩
  · intro r member
    exact replay_live_register _ source target live r (needed r.val (by have := r.isLt; omega) member)
  · intro member
    exact replay_live_flags _ source target live (needed 32 (by decide) member)

theorem replay_pc_agree (instruction : Instr) (summary : SPromote.Static.Effects)
    (raw : SPromote.Static.effects instruction = some summary)
    (source target : Arm64.State) (inputs : SPromote.PureSound.EqualInputs summary.uses source target)
    (stack : source.sp = target.sp) (pc : source.pc = target.pc) :
    (Arm64.exec instruction source).pc = (Arm64.exec instruction target).pc := by
  cases instruction with
  | branch link offset => cases link <;> simp [Arm64.exec,pc]
  | branchCond cond offset =>
    have uses := SPromote.PureSound.input_subsets summary _ _ raw
    have flags := inputs.2 (uses 32 (by simp))
    simp only [Arm64.exec,flags,pc]
  | compareBranch width nonzero r offset =>
    have uses := SPromote.PureSound.input_subsets summary _ _ raw
    have read := SPromote.PureSound.read_width summary.uses source target inputs stack width r false uses
    simp only [Arm64.exec,read,pc]
  | testBranch nonzero r bit offset =>
    have uses := SPromote.PureSound.input_subsets summary _ _ raw
    have read := SPromote.PureSound.read_input summary.uses source target inputs r uses
    simp only [Arm64.exec,read,pc]
  | branchReg r returned =>
    have uses := SPromote.PureSound.input_subsets summary _ _ raw
    exact SPromote.PureSound.read_input summary.uses source target inputs r uses
  | _ =>
    change source.pc+4 = target.pc+4
    rw [pc]

#print axioms replay_static_inputs
#print axioms replay_pc_agree
end SDscan.Split.InlineIdent
