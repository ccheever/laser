import Validator.Showcase.LexerCore.CommentWhitespace
import Validator.Showcase.LexerCore.ScanRead
import Validator.Showcase.LexerCore.ScanContinue

/-!
[inferred] Complete comment route through the real outer body, from the source
load to its pending outer break. All later token work is skipped by that break.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compose the complete frozen comment body path.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan.Comment
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

private theorem with_todo (live : LiveFrame fn c) (todo : List Task) :
    LiveFrame fn { c with todo := todo } := live.after rfl rfl (Nat.le_refl _) live.fresh

def afterComment : Stmt := match afterWhite with | .seq _ rest => rest | _ => .skip

 theorem body_checked (a : EntryInput) (helpers : HelperSummaries a) (c : Config)
    (initial current : LexState) (start finish cursor available : Nat)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (endRead : Inputs c [("end@1289",u64 finish)]) (inside : cursor < finish)
    (slash : c.state.mem (a.source+BitVec.ofNat 64 cursor) = 47)
    (nextSlash : c.state.mem (a.source+BitVec.ofNat 64 (cursor+1)) = 47) :
    ∃ t, Checked lexerS3 a body c .breakLoop [] t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Effect LaserFragment.fn_934 c t (fun _ => False) ∧
      (∀ mode, loopExit mode t.todo = loopExit mode c.todo) := by
  let frontEntry := { c with todo := .stmt bodyLeftTail :: .stmt bodyRightTail :: c.todo }
  let frontRight : Stmt := .seq (.seq whitespaceBranchCode afterWhite) captureBegin
  let readEntry := { c with todo := .stmt frontRight :: frontEntry.todo }
  obtain ⟨r,readPath,readFrame,rLive,rInv,rEffect,readInputs⟩ := read_checked a readEntry initial current
    start finish cursor available (with_todo live _) inv endRead inside
  have byteEq : (Value.bits .w8 (readEntry.state.mem (a.source+BitVec.ofNat 64 cursor))) = u8 47 := by
    rw [show readEntry.state.mem (a.source+BitVec.ofNat 64 cursor) = (47 : BitVec 8) from slash]
    rfl
  have slashInput : Inputs r [("c@1484",u8 47)] := by
    rw [byteEq] at readInputs
    exact readInputs
  let whiteEntry := { r with todo := .stmt afterWhite :: .stmt captureBegin :: frontEntry.todo }
  obtain ⟨w,whitePath,wLive,wInv,wEffect,wInput⟩ := whitespace_checked a whiteEntry initial current
    start finish cursor available (with_todo rLive _) rInv slashInput
  have prefixEffect : Effect LaserFragment.fn_934 c w (fun _ => False) := rEffect.trans wEffect
  have mem : w.state.mem = c.state.mem := by
    funext addr
    exact (prefixEffect.2.2.2.2.1 addr (by simp)).1
  let branchEntry := { w with todo := .stmt afterComment :: .stmt captureBegin :: frontEntry.todo }
  obtain ⟨t,branchPath,afterLive,afterInv,branchEffect,stack⟩ := branch_checked a helpers branchEntry initial current
    start finish cursor available (with_todo wLive _) wInv inside wInput (by simpa only [branchEntry,mem] using nextSlash)
  have afterWhiteShape : afterWhite = .seq branch afterComment := rfl
  have afterWhitePath : Checked lexerS3 a afterWhite
      { w with todo := .stmt captureBegin :: frontEntry.todo } .breakLoop [] t := by
    rw [afterWhiteShape]
    exact checked_seq_exit branchPath (by decide)
  have whitePairPath : Checked lexerS3 a (.seq whitespaceBranchCode afterWhite)
      { r with todo := .stmt captureBegin :: frontEntry.todo } .breakLoop [] t :=
    checked_seq whitePath afterWhitePath
  have rightPath : Checked lexerS3 a frontRight { r with todo := frontEntry.todo } .breakLoop [] t :=
    checked_seq_exit whitePairPath (by decide)
  have frontPath : Checked lexerS3 a front frontEntry .breakLoop [] t := by
    rw [front_code]
    exact checked_seq readPath rightPath
  have leftPath : Checked lexerS3 a (.seq front bodyLeftTail)
      { c with todo := .stmt bodyRightTail :: c.todo } .breakLoop [] t := checked_seq_exit frontPath (by decide)
  have checked : Checked lexerS3 a body c .breakLoop [] t := by
    rw [body_front_code]
    exact checked_seq_exit leftPath (by decide)
  have effect : Effect LaserFragment.fn_934 c t (fun _ => False) := prefixEffect.trans branchEffect
  refine ⟨t,checked,afterLive,afterInv,effect,?_⟩
  intro mode
  simpa only [branchEntry,frontEntry,loopExit] using stack mode

#print axioms body_checked
end Validator.Showcase.FragmentV1.Lexer.Scan.Comment
