import Validator.Showcase.LexerCore.CommentBranch

/-!
[inferred] A slash takes the false arm of the actual inlined whitespace test;
no cursor increment or continue is executed on this path.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked nonspace route into the comment test.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan.Comment
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

private def whiteEnv : Symbolic.Env :=
  [("$shortCircuitResult10",.bool false),("$equalityRight12",u8 9),("$equalityLeft11",u8 47),
   ("$shortCircuitResult10",.bool false),("$shortCircuitLeft9",.bool false),("$equalityRight8",u8 32),
   ("$equalityLeft7",u8 47),("$eagerPredicateArgument6",u8 47),("c@1484",u8 47)]

private theorem whitespace_exec (locals : List Local) (decls : PrefixDeclarations locals) :
    Symbolic.exec locals scanKeep Symbolic.noLengths [("c@1484",u8 47)] whitespaceBranchCode = .ok (whiteEnv,none) := by
  rcases decls with ⟨d0,d1,d2,d3,d4,d5,d6,d7,d8,d9,d10,d11,d12,d13⟩
  rw [space_branch_code]
  simp [spacePrepCode,whitespaceBranchCode,Symbolic.exec,Symbolic.eval,Symbolic.read,List.find?,
    scanKeep,scanReadonly,d4,d5,d6,d7,d8,d9,d10,whiteEnv,u8,Ty.accepts,Value.asBool,unsigned_eq,bits_beq,Width.bits,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

 theorem whitespace_checked (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat) (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available) (input : Inputs c [("c@1484",u8 47)]) :
    ∃ t, Checked lexerS3 a whitespaceBranchCode c .normal [] t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧ Effect LaserFragment.fn_934 c t (fun _ => False) ∧
      Inputs t [("c@1484",u8 47)] := by
  obtain ⟨t,checked,frame,afterLive,afterInv,effect,agree⟩ := scalar_checked a c whitespaceBranchCode initial current
    finish cursor available _ _ live inv input (whitespace_exec _ frozen_prefix_declarations)
  refine ⟨t,checked,afterLive,afterInv,effect,?_⟩
  apply inputs_of_agrees agree
  simp [whiteEnv,Symbolic.read,Option.toExcept]

#print axioms whitespace_checked
end Validator.Showcase.FragmentV1.Lexer.Scan.Comment
