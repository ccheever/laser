import SDscan.Split.HelperIdent.ContextPure
import SPromote.ControlFrame

/-! [inferred] Unchanged physical branches preserve all live values except
BL's actual LR write. Equal current PCs and checked branch operands give equal
successor PCs, with no relocation or call-summary clobber assumption.
-- @ref LLP 0002.003#34-producers — distinguish a physical BL word from an entire callee summary.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

def isLink : Instr → Bool | .branch true _ => true | _ => false

theorem control_view (i : Instr) (eligible : SPromote.ControlFrame.supported i = true)
    (frame : Addr) (s : Arm64.State) (q : Nat) :
    SPromote.WordView.view 3238 frame (Arm64.exec i s) q =
      if isLink i && decide (q = 30) then s.pc+(4#64) else SPromote.WordView.view 3238 frame s q := by
  cases i <;> simp only [SPromote.ControlFrame.supported] at eligible <;> try contradiction
  all_goals try rfl
  case branch link off =>
    cases link with
    | false => rfl
    | true =>
      change SPromote.WordView.view 3238 frame {s.writeX 30 (s.pc+4) with pc := s.pc+off} q = _
      rw [SPromote.WordView.pc,show (30 : Reg) = Recipe.reg 30 from rfl,SPromote.WordView.write_register]
      simp only [SPromote.Placement.write,isLink,Bool.true_and,decide_eq_true_eq,show (30 : Fin 31).val = 30 from rfl]
      rfl

theorem control_pc (i : Instr) (eligible : SPromote.ControlFrame.supported i = true) (summary : SPromote.Static.Effects)
    (shape : SPromote.Static.effects i = some summary) (source target : Arm64.State)
    (inputs : SPromote.PureSound.EqualInputs summary.uses source target) (stack : source.sp = target.sp) (pc : source.pc = target.pc) :
    (Arm64.exec i source).pc = (Arm64.exec i target).pc := by
  cases i <;> simp only [SPromote.ControlFrame.supported] at eligible <;> try contradiction
  case branch link off => simp only [Arm64.exec,pc]
  case branchCond condition off =>
    have flag := inputs.2 (by rw [←Option.some.inj shape,SPromote.SummarySound.mem_normalize_uses]; simp)
    simp only [Arm64.exec,pc,flag]
  case compareBranch width nonzero rt off =>
    have read := SPromote.PureSound.read_width summary.uses source target inputs stack width rt false
      (fun q member => by rw [←Option.some.inj shape,SPromote.SummarySound.mem_normalize_uses]; exact member)
    simp only [Arm64.exec,pc,read]
  case testBranch nonzero rt bit off =>
    have read := SPromote.PureSound.read_input summary.uses source target inputs rt
      (fun q member => by rw [←Option.some.inj shape,SPromote.SummarySound.mem_normalize_uses]; exact member)
    simp only [Arm64.exec,pc,read]
  case branchReg rn ret =>
    have read := SPromote.PureSound.read_input summary.uses source target inputs rn
      (fun q member => by rw [←Option.some.inj shape,SPromote.SummarySound.mem_normalize_uses]; exact member)
    exact read

theorem control_definitions (index : Nat) (notGate : gate index = false) (notAt : atCall index = false)
    (eligible : SPromote.ControlFrame.supported (Typing.instruction index) = true) :
    definitions index = if isLink (Typing.instruction index) then [30] else [] := by
  unfold definitions
  simp only [notGate,notAt,Bool.false_eq_true,↓reduceIte]
  cases instr : Typing.instruction index <;> simp only [instr,SPromote.ControlFrame.supported] at eligible <;> try contradiction
  all_goals try rfl
  case branch link off => cases link <;> rfl

theorem control_home_definitions (index : Nat) (notGate : gate index = false) (notAt : atCall index = false)
    (eligible : SPromote.ControlFrame.supported (Typing.instruction index) = true) : homeDefinitions index = [] := by
  unfold homeDefinitions
  simp only [notGate,notAt,Bool.false_eq_true,↓reduceIte]
  cases instr : Typing.instruction index <;> simp_all [SPromote.ControlFrame.supported]

#print axioms control_pc
end SDscan.Split.HelperIdent.Contextual
