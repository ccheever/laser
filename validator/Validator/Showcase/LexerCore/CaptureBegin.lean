import Validator.Showcase.LexerCore.CommentCode
import Validator.Showcase.LexerCore.ScanScalar
import Validator.Showcase.LexerCore.Rules.PureCertificates

/-!
[inferred] The noncomment route copies the actual cursor into begin and the
column arithmetic operands. No assumption that these temporaries were already
initialized is required before their own setup statements execute.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — initialize token-start and diagnostic operands.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scan
open Hoare.CoreRules
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

private theorem init_decl : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$initializer25")) =
    some ⟨"$initializer25",.int .w64 .unsigned .size,"$initializer25"⟩ := rfl
private theorem begin_decl : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "begin@1610")) =
    some ⟨"begin@1610",.int .w64 .unsigned .size,"begin@1610"⟩ := rfl
private theorem lhs_decl : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$lhs26")) =
    some ⟨"$lhs26",.int .w64 .unsigned .size,"$lhs26"⟩ := rfl
private theorem rhs_decl : LaserFragment.fn_934.locals.find? (fun d => decide (d.name = "$rhs27")) =
    some ⟨"$rhs27",.int .w64 .unsigned .size,"$rhs27"⟩ := rfl

def initializeBegin : Stmt := match afterWhite with | .seq _ capture => capture | _ => .skip

private theorem initialize_exec (locals : List Local) (cursor : Nat)
    (decl : locals.find? (fun d => decide (d.name = "$initializer25")) =
      some ⟨"$initializer25",.int .w64 .unsigned .size,"$initializer25"⟩) :
    Symbolic.exec locals scanKeep Symbolic.noLengths [("i@1393",u64 cursor)] initializeBegin =
      .ok ([("$initializer25",u64 cursor),("i@1393",u64 cursor)],none) := by
  have shape : initializeBegin = .assign "$initializer25" (.local "i@1393") := rfl
  rw [shape]
  exact Symbolic.pure_assign rfl decl (by decide) rfl

private theorem capture_exec (locals : List Local) (cursor base : Nat)
    (beginDecl : locals.find? (fun d => decide (d.name = "begin@1610")) = some ⟨"begin@1610",.int .w64 .unsigned .size,"begin@1610"⟩)
    (lhsDecl : locals.find? (fun d => decide (d.name = "$lhs26")) = some ⟨"$lhs26",.int .w64 .unsigned .size,"$lhs26"⟩)
    (rhsDecl : locals.find? (fun d => decide (d.name = "$rhs27")) = some ⟨"$rhs27",.int .w64 .unsigned .size,"$rhs27"⟩) :
    Symbolic.exec locals scanKeep Symbolic.noLengths [("$initializer25",u64 cursor),("s@1319.base",u64 base)] captureBegin =
      .ok ([("$rhs27",u64 base),("$lhs26",u64 cursor),("begin@1610",u64 cursor),
        ("$initializer25",u64 cursor),("s@1319.base",u64 base)],none) := by
  have shape : captureBegin = .seq (.assign "begin@1610" (.local "$initializer25"))
      (.seq (.assign "$lhs26" (.local "begin@1610")) (.assign "$rhs27" (.local "s@1319.base"))) := rfl
  rw [shape]
  simp [Symbolic.exec,Symbolic.eval,Symbolic.read,List.find?,scanKeep,scanReadonly,beginDecl,lhsDecl,rhsDecl,
    u64,Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

 theorem initialize_begin_checked (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat) (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available) :
    ∃ t, Checked lexerS3 a initializeBegin c .normal [] t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧ Effect LaserFragment.fn_934 c t (fun _ => False) ∧
      Inputs t [("$initializer25",u64 cursor)] := by
  have input : Inputs c [("i@1393",u64 cursor)] := by
    intro nv member
    simp only [List.mem_singleton] at member
    subst nv
    exact inv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 ("i@1393",u64 cursor) (by simp)
  obtain ⟨t,path,frame,afterLive,afterInv,effect,agree⟩ := scalar_checked a c initializeBegin initial current
    finish cursor available _ _ live inv input (initialize_exec _ cursor init_decl)
  refine ⟨t,path,afterLive,afterInv,effect,?_⟩
  apply inputs_of_agrees agree
  simp [Symbolic.read,Option.toExcept]

 theorem capture_begin_checked (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat) (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (initialized : Inputs c [("$initializer25",u64 cursor)]) :
    ∃ t, Checked lexerS3 a captureBegin c .normal [] t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧ Effect LaserFragment.fn_934 c t (fun _ => False) ∧
      Inputs t [("begin@1610",u64 cursor),("$lhs26",u64 cursor),("$rhs27",u64 current.base)] := by
  have input : Inputs c [("$initializer25",u64 cursor),("s@1319.base",u64 current.base)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · exact initialized ("$initializer25",u64 cursor) (by simp)
    · exact inv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 ("s@1319.base",u64 current.base) (by simp [LexState.values])
  obtain ⟨t,path,frame,afterLive,afterInv,effect,agree⟩ := scalar_checked a c captureBegin initial current
    finish cursor available _ _ live inv input (capture_exec _ cursor current.base begin_decl lhs_decl rhs_decl)
  refine ⟨t,path,afterLive,afterInv,effect,?_⟩
  apply inputs_of_agrees agree
  simp [Symbolic.read,Option.toExcept]

#print axioms initialize_begin_checked
#print axioms capture_begin_checked
end Validator.Showcase.FragmentV1.Lexer.Scan
