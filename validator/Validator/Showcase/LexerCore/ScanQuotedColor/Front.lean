import Validator.Showcase.LexerCore.ScanQuotedColor.Syntax

/-!
[inferred] The three quoted/color bytes take the same nonspace, noncomment prefix.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked initialized byte load and token start.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def suffixEnv (byte cursor base : Nat) : Symbolic.Env :=
  [("$rhs27",u64 base),
   ("$lhs26",u64 cursor),
   ("begin@1610",u64 cursor),
   ("$initializer25",u64 cursor),
   ("$shortCircuitResult18",.bool false),
   ("$shortCircuitLeft17",.bool false),
   ("$equalityRight16",u8 47),
   ("$equalityLeft15",u8 byte),
   ("$shortCircuitResult10",.bool false),
   ("$equalityRight12",u8 9),
   ("$equalityLeft11",u8 byte),
   ("$shortCircuitResult10",.bool false),
   ("$shortCircuitLeft9",.bool false),
   ("$equalityRight8",u8 32),
   ("$equalityLeft7",u8 byte),
   ("$eagerPredicateArgument6",u8 byte),
   ("c@1484",u8 byte),
   ("i@1393",u64 cursor),
   ("s@1319.base",u64 base)]

def suffix : Stmt := right front

theorem suffix_run (selected : QuotedColor byte) :
    Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths
      [("c@1484",u8 byte),("i@1393",u64 cursor),("s@1319.base",u64 base)] suffix =
      .ok (suffixEnv byte cursor base,none) := by
  rcases selected with rfl | rfl | rfl <;> rfl

theorem front_checked (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available byte : Nat)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (endRead : Inputs c [("end@1289",u64 finish)]) (inside : cursor < finish)
    (selected : QuotedColor byte) (byteEq : byteAt a c.state.mem cursor = byte) :
    ∃ t, Checked lexerS3 a front c .normal [] t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Effect LaserFragment.fn_934 c t (fun _ => False) ∧
      Inputs t [("c@1484",u8 byte),("begin@1610",u64 cursor),("$lhs26",u64 cursor),("$rhs27",u64 current.base)] := by
  let d := {c with todo := .stmt suffix :: c.todo}
  obtain ⟨r,read,frame,liveR,invR,effR,byteRead⟩ := read_checked a d initial current
    start finish cursor available (Split.live_todo live _) inv endRead inside
  have actualByte : .bits .w8 (c.state.mem (a.source+BitVec.ofNat 64 cursor)) = u8 byte := by
    rw [← byteEq]
    simp only [u8,byteAt,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  have argument : Inputs r [("c@1484",u8 byte),("i@1393",u64 cursor),("s@1319.base",u64 current.base)] := by
    intro nv hn
    simp only [List.mem_cons,List.mem_nil_iff,or_false] at hn
    rcases hn with rfl | rfl | rfl
    · rw [← actualByte]
      exact byteRead ("c@1484",.bits .w8 (c.state.mem (a.source+BitVec.ofNat 64 cursor))) (by simp [d])
    · exact invR.2.2.2.2.2.2.2.2.2.2.2.2.2.1 _ (by simp)
    · exact invR.2.2.2.2.2.2.2.2.2.2.2.2.2.1 _ (by simp [LexState.values])
  let e := {r with todo := c.todo}
  obtain ⟨t,checked,frameT,liveT,invT,effT,agree⟩ := scalar_checked a e suffix initial current
    finish cursor available _ _ (Split.live_todo liveR _) invR argument (suffix_run selected)
  have path : Checked lexerS3 a front c .normal [] t := by
    have shape : front = .seq readPrefixCode suffix := rfl
    rw [shape]
    exact checked_seq read checked
  refine ⟨t,path,liveT,invT,effR.trans effT,?_⟩
  apply inputs_of_agrees agree
  simp [suffixEnv,Symbolic.read,List.find?,Option.toExcept]

#print axioms front_checked

end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
