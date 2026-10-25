import Validator.Showcase.LexerCore.CommentTest

/-!
[inferred] Select the actual nested short-circuit arm and then the actual outer
break. The checked segment stops at the pending break, preserving its nearest
loop marker; it does not pretend the whole scan has returned yet.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — exact short-circuit control and nearest-loop break.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan.Comment
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

private theorem with_todo (live : LiveFrame fn c) (todo : List Task) :
    LiveFrame fn { c with todo := todo } := live.after rfl rfl (Nat.le_refl _) live.fresh

private theorem local_bool (input : Inputs c [(name,.bool flag)]) :
    evalBool c.frame c.state (.local name) = .ok flag := by
  have read := input (name,.bool flag) (by simp)
  simp [evalBool,eval,read,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem preparation_checked (a : EntryInput) (helpers : HelperSummaries a) (c : Config)
    (initial current : LexState) (start finish cursor available : Nat)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available) (inside : cursor < finish)
    (input : Inputs c [("c@1484",u8 47)]) :
    ∃ t, Checked lexerS3 a preparation c .normal [] t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Effect LaserFragment.fn_934 c t (fun _ => False) ∧
      Inputs t [("$shortCircuitResult18",.bool
        (decide (c.state.mem (a.source+BitVec.ofNat 64 (cursor+1)) = 47)))] := by
  let leftRest : Stmt := .seq storeLeft (.seq storeResult lookahead)
  let rightRest : Stmt := .seq storeResult lookahead
  let pairEntry := { c with todo := .stmt leftRest :: c.todo }
  obtain ⟨p,pair,pLive,pInv,pEffect,pInputs⟩ := pair_checked a pairEntry initial current
    start finish cursor available (with_todo live _) inv input
  let leftEntry := { p with todo := .stmt rightRest :: c.todo }
  obtain ⟨l,left,lLive,lInv,lEffect,lInputs⟩ := left_checked a leftEntry initial current
    start finish cursor available (with_todo pLive _) pInv pInputs
  let resultEntry := { l with todo := .stmt lookahead :: c.todo }
  obtain ⟨r,result,rLive,rInv,rEffect,rInputs⟩ := result_checked a resultEntry initial current
    start finish cursor available (with_todo lLive _) lInv lInputs
  let armEntry := { r with todo := c.todo }
  obtain ⟨t,armPath,afterLive,afterInv,armEffect,flag⟩ := arm_checked a helpers armEntry initial current
    start finish cursor available (with_todo rLive _) rInv inside
  have skip : Checked lexerS3 a .skip
      { r with todo := .branch (.local "$shortCircuitLeft17") arm .skip :: c.todo }
      .normal [] { r with todo := .branch (.local "$shortCircuitLeft17") arm .skip :: c.todo } :=
    checked_skip lexerS3 a _
  have selected : Checked lexerS3 a lookahead armEntry .normal [] t := by
    rw [lookahead_shape]
    exact checked_ite (.local "$shortCircuitLeft17") skip (local_bool rInputs) armPath
  have rightPath : Checked lexerS3 a rightRest { l with todo := c.todo } .normal [] t :=
    checked_seq result selected
  have leftPath : Checked lexerS3 a leftRest { p with todo := c.todo } .normal [] t :=
    checked_seq left rightPath
  have checked : Checked lexerS3 a preparation c .normal [] t := by
    rw [preparation_shape]
    exact checked_seq pair leftPath
  have prefixEffect : Effect LaserFragment.fn_934 c r (fun _ => False) :=
    (pEffect.trans lEffect).trans rEffect
  have mem : r.state.mem = c.state.mem := by
    funext addr
    exact (prefixEffect.2.2.2.2.1 addr (by simp)).1
  have effect : Effect LaserFragment.fn_934 c t (fun _ => False) := prefixEffect.trans armEffect
  refine ⟨t,checked,afterLive,afterInv,effect,?_⟩
  simpa only [armEntry,mem] using flag

 theorem branch_checked (a : EntryInput) (helpers : HelperSummaries a) (c : Config)
    (initial current : LexState) (start finish cursor available : Nat)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available) (inside : cursor < finish)
    (input : Inputs c [("c@1484",u8 47)])
    (nextSlash : c.state.mem (a.source+BitVec.ofNat 64 (cursor+1)) = 47) :
    ∃ t, Checked lexerS3 a branch c .breakLoop [] t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Effect LaserFragment.fn_934 c t (fun _ => False) ∧
      (∀ mode, loopExit mode t.todo = loopExit mode c.todo) := by
  let prepEntry := { c with todo := .branch (.local "$shortCircuitResult18") .breakLoop .skip :: c.todo }
  obtain ⟨p,prepared,pLive,pInv,pEffect,pFlag⟩ := preparation_checked a helpers prepEntry initial current
    start finish cursor available (with_todo live _) inv inside input
  have trueFlag : Inputs p [("$shortCircuitResult18",.bool true)] := by
    simpa only [prepEntry,nextSlash,decide_true] using pFlag
  let breakEntry := { p with todo := c.todo }
  let t := { p with todo := .stmt .breakLoop :: c.todo }
  have breakPath : Checked lexerS3 a .breakLoop breakEntry .breakLoop [] t :=
    ⟨0,.breakLoop (.refl _) rfl rfl,trivial,immutable_refl lexerS3 a _⟩
  have checked : Checked lexerS3 a branch c .breakLoop [] t := by
    rw [branch_shape]
    exact checked_ite (.local "$shortCircuitResult18") prepared (local_bool trueFlag) breakPath
  refine ⟨t,checked,with_todo pLive _,pInv,pEffect,?_⟩
  intro mode
  rfl

#print axioms preparation_checked
#print axioms branch_checked
end Validator.Showcase.FragmentV1.Lexer.Scan.Comment
