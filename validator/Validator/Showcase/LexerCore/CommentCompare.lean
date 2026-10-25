import Validator.Showcase.LexerCore.CommentCode
import Validator.Showcase.LexerCore.ScanScalar

/-!
[inferred] Compare the returned byte through the frozen copy and comparison
statements. These finite scalar certificates keep the caller state protected.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked comment-result handling.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan.Comment
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

private theorem copy_decl : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityLeft23")) =
    some ⟨"$equalityLeft23",.int .w8 .unsigned .machine,"$equalityLeft23"⟩ := rfl
private theorem rhs_decl : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityRight24")) =
    some ⟨"$equalityRight24",.int .w8 .unsigned .machine,"$equalityRight24"⟩ := rfl
private theorem result_decl : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitResult18")) =
    some ⟨"$shortCircuitResult18",.bool,"$shortCircuitResult18"⟩ := rfl

private theorem copy_exec (locals : List Local) (next : BitVec 8)
    (decl : locals.find? (fun d => decide (d.name = "$equalityLeft23")) =
      some ⟨"$equalityLeft23",.int .w8 .unsigned .machine,"$equalityLeft23"⟩) :
    Symbolic.exec locals scanKeep Symbolic.noLengths [("$callResult22",.bits .w8 next)] copyResult =
      .ok ([("$equalityLeft23",.bits .w8 next),("$callResult22",.bits .w8 next)],none) := by
  rw [copy_shape]
  simp [Symbolic.exec,Symbolic.eval,Symbolic.read,List.find?,scanKeep,scanReadonly,decl,Ty.accepts,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

private theorem comparison_exec (locals : List Local) (next : BitVec 8)
    (right : locals.find? (fun d => decide (d.name = "$equalityRight24")) =
      some ⟨"$equalityRight24",.int .w8 .unsigned .machine,"$equalityRight24"⟩)
    (result : locals.find? (fun d => decide (d.name = "$shortCircuitResult18")) =
      some ⟨"$shortCircuitResult18",.bool,"$shortCircuitResult18"⟩) :
    Symbolic.exec locals scanKeep Symbolic.noLengths [("$equalityLeft23",.bits .w8 next)] comparison =
      .ok ([("$shortCircuitResult18",.bool (decide (next=47))),("$equalityRight24",u8 47),
        ("$equalityLeft23",.bits .w8 next)],none) := by
  rw [comparison_shape]
  simp [Symbolic.exec,Symbolic.eval,Symbolic.read,List.find?,scanKeep,scanReadonly,right,result,
    u8,Ty.accepts,Value.asBool,unsigned_eq,bits_beq,Width.bits,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

 theorem copy_checked (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat) (next : BitVec 8) (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (input : Inputs c [("$callResult22",.bits .w8 next)]) :
    ∃ t, Checked lexerS3 a copyResult c .normal [] t ∧ t.frame = c.frame ∧
      LiveFrame LaserFragment.fn_934 t ∧ ScanInvariant a t initial current start finish cursor available ∧
      Effect LaserFragment.fn_934 c t (fun _ => False) ∧ Inputs t [("$equalityLeft23",.bits .w8 next)] := by
  obtain ⟨t,checked,frame,afterLive,afterInv,effect,agree⟩ := scalar_checked a c copyResult initial current
    finish cursor available _ _ live inv input (copy_exec _ next copy_decl)
  refine ⟨t,checked,frame,afterLive,afterInv,effect,?_⟩
  apply inputs_of_agrees agree
  simp [Symbolic.read,Option.toExcept]

 theorem comparison_checked (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat) (next : BitVec 8) (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (input : Inputs c [("$equalityLeft23",.bits .w8 next)]) :
    ∃ t, Checked lexerS3 a comparison c .normal [] t ∧ t.frame = c.frame ∧
      LiveFrame LaserFragment.fn_934 t ∧ ScanInvariant a t initial current start finish cursor available ∧
      Effect LaserFragment.fn_934 c t (fun _ => False) ∧ Inputs t [("$shortCircuitResult18",.bool (decide (next=47)))] := by
  obtain ⟨t,checked,frame,afterLive,afterInv,effect,agree⟩ := scalar_checked a c comparison initial current
    finish cursor available _ _ live inv input (comparison_exec _ next rhs_decl result_decl)
  refine ⟨t,checked,frame,afterLive,afterInv,effect,?_⟩
  apply inputs_of_agrees agree
  simp [Symbolic.read,Option.toExcept]

#print axioms copy_checked
#print axioms comparison_checked
end Validator.Showcase.FragmentV1.Lexer.Scan.Comment
