import Validator.Showcase.LexerCore.CommentArm

/-!
[inferred] The short-circuit left test and its two flag assignments are
separate scalar certificates, so their kernel proofs stay shallow.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — actual comment short-circuit preparation.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan.Comment
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def testPair : Stmt := match preparation with | .seq pair _ => pair | _ => .skip

def storeLeft : Stmt := match preparation with | .seq _ (.seq store _) => store | _ => .skip

def storeResult : Stmt := match preparation with | .seq _ (.seq _ (.seq store _)) => store | _ => .skip

 theorem preparation_shape : preparation = .seq testPair (.seq storeLeft (.seq storeResult lookahead)) := rfl
 theorem lookahead_shape : lookahead = .ite .skip (.local "$shortCircuitLeft17") arm .skip := rfl
 theorem branch_shape : branch = .ite preparation (.local "$shortCircuitResult18") .breakLoop .skip := rfl

private theorem decl15 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityLeft15")) =
    some ⟨"$equalityLeft15",.int .w8 .unsigned .machine,"$equalityLeft15"⟩ := rfl
private theorem decl16 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$equalityRight16")) =
    some ⟨"$equalityRight16",.int .w8 .unsigned .machine,"$equalityRight16"⟩ := rfl
private theorem decl17 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitLeft17")) =
    some ⟨"$shortCircuitLeft17",.bool,"$shortCircuitLeft17"⟩ := rfl
private theorem decl18 : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$shortCircuitResult18")) =
    some ⟨"$shortCircuitResult18",.bool,"$shortCircuitResult18"⟩ := rfl

private theorem pair_exec (locals : List Local)
    (left : locals.find? (fun d => decide (d.name = "$equalityLeft15")) = some ⟨"$equalityLeft15",.int .w8 .unsigned .machine,"$equalityLeft15"⟩)
    (right : locals.find? (fun d => decide (d.name = "$equalityRight16")) = some ⟨"$equalityRight16",.int .w8 .unsigned .machine,"$equalityRight16"⟩) :
    Symbolic.exec locals scanKeep Symbolic.noLengths [("c@1484",u8 47)] testPair =
      .ok ([("$equalityRight16",u8 47),("$equalityLeft15",u8 47),("c@1484",u8 47)],none) := by
  have shape : testPair = .seq (.assign "$equalityLeft15" (.local "c@1484")) (.assign "$equalityRight16" (.lit (u8 47))) := rfl
  rw [shape]
  simp [Symbolic.exec,Symbolic.eval,Symbolic.read,List.find?,scanKeep,scanReadonly,left,right,u8,Ty.accepts,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

private theorem left_exec (locals : List Local)
    (decl : locals.find? (fun d => decide (d.name = "$shortCircuitLeft17")) = some ⟨"$shortCircuitLeft17",.bool,"$shortCircuitLeft17"⟩) :
    Symbolic.exec locals scanKeep Symbolic.noLengths [("$equalityRight16",u8 47),("$equalityLeft15",u8 47)] storeLeft =
      .ok ([("$shortCircuitLeft17",.bool true),("$equalityRight16",u8 47),("$equalityLeft15",u8 47)],none) := by
  have shape : storeLeft = .assign "$shortCircuitLeft17" (.andThen (.lit (.bool true))
      (.binary .eq .unsigned (.local "$equalityLeft15") (.local "$equalityRight16"))) := rfl
  rw [shape]
  simp [Symbolic.exec,Symbolic.eval,Symbolic.read,List.find?,scanKeep,scanReadonly,decl,u8,Ty.accepts,Value.asBool,
    unsigned_eq,bits_beq,Width.bits,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

private theorem result_exec (locals : List Local)
    (decl : locals.find? (fun d => decide (d.name = "$shortCircuitResult18")) = some ⟨"$shortCircuitResult18",.bool,"$shortCircuitResult18"⟩) :
    Symbolic.exec locals scanKeep Symbolic.noLengths [("$shortCircuitLeft17",.bool true)] storeResult =
      .ok ([("$shortCircuitResult18",.bool true),("$shortCircuitLeft17",.bool true)],none) := by
  have shape : storeResult = .assign "$shortCircuitResult18" (.local "$shortCircuitLeft17") := rfl
  rw [shape]
  simp [Symbolic.exec,Symbolic.eval,Symbolic.read,List.find?,scanKeep,scanReadonly,decl,Ty.accepts,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq]

 theorem pair_checked (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat) (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available) (input : Inputs c [("c@1484",u8 47)]) :
    ∃ t, Checked lexerS3 a testPair c .normal [] t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧ Effect LaserFragment.fn_934 c t (fun _ => False) ∧
      Inputs t [("$equalityRight16",u8 47),("$equalityLeft15",u8 47)] := by
  obtain ⟨t,checked,frame,afterLive,afterInv,effect,agree⟩ := scalar_checked a c testPair initial current
    finish cursor available _ _ live inv input (pair_exec _ decl15 decl16)
  refine ⟨t,checked,afterLive,afterInv,effect,?_⟩
  apply inputs_of_agrees agree
  simp [Symbolic.read,Option.toExcept]

 theorem left_checked (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat) (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (input : Inputs c [("$equalityRight16",u8 47),("$equalityLeft15",u8 47)]) :
    ∃ t, Checked lexerS3 a storeLeft c .normal [] t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧ Effect LaserFragment.fn_934 c t (fun _ => False) ∧
      Inputs t [("$shortCircuitLeft17",.bool true)] := by
  obtain ⟨t,checked,frame,afterLive,afterInv,effect,agree⟩ := scalar_checked a c storeLeft initial current
    finish cursor available _ _ live inv input (left_exec _ decl17)
  refine ⟨t,checked,afterLive,afterInv,effect,?_⟩
  apply inputs_of_agrees agree
  simp [Symbolic.read,Option.toExcept]

 theorem result_checked (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat) (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (input : Inputs c [("$shortCircuitLeft17",.bool true)]) :
    ∃ t, Checked lexerS3 a storeResult c .normal [] t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧ Effect LaserFragment.fn_934 c t (fun _ => False) ∧
      Inputs t [("$shortCircuitLeft17",.bool true)] := by
  obtain ⟨t,checked,frame,afterLive,afterInv,effect,agree⟩ := scalar_checked a c storeResult initial current
    finish cursor available _ _ live inv input (result_exec _ decl18)
  refine ⟨t,checked,afterLive,afterInv,effect,?_⟩
  apply inputs_of_agrees agree
  simp [Symbolic.read,Option.toExcept]

#print axioms pair_checked
#print axioms left_checked
#print axioms result_checked
end Validator.Showcase.FragmentV1.Lexer.Scan.Comment
