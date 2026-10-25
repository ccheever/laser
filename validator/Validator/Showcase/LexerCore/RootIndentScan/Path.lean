import Validator.Showcase.LexerCore.RootIndentScan.ScalarPath

/-!
[inferred] Reuse checked helper segments under the actual root continuation,
weakening only write ranges whose byte credits were proved arithmetically.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — complete root effects for composed helper segments.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare Hoare.CoreRules

 theorem checked_path (a : EntryInput) (c t : Config) (stmt : Stmt) (rest : List Task)
    (todo : c.todo = .stmt stmt :: rest)
    (checked : Checked lexerS3 a stmt {c with todo := rest} .normal [] t)
    (effect : Effect LaserFragment.fn_935 c t (rootWrites a)) : Path a c t := by
  have start : {{c with todo := rest} with todo := .stmt stmt :: rest} = c :=
    Split.restore_todo todo
  refine ⟨checked.count,?_,by simpa only [start] using checked.safe,checked.immutable,effect⟩
  cases checked.segment with
  | normal path _ _ => simpa only [start] using path

 theorem token_range_root (a : EntryInput) (first count : Nat)
    (credit : first+count ≤ 2*a.n+1) :
    ∀ addr, TokenRange a first count addr → rootWrites a addr := by
  intro addr inside
  rcases inside with ⟨lower,upper⟩
  apply Or.inl
  change a.tokens.toNat+16*0 ≤ addr.toNat ∧ addr.toNat < a.tokens.toNat+16*0+16*(2*a.n+1)
  constructor <;> omega

 theorem level_range_root (a : EntryInput) (i : Nat) (inside : i < 5793) :
    ∀ addr, ByteRange a.scratch (16*i) 9 addr → rootWrites a addr := by
  intro addr member
  exact Or.inr (Or.inr (Or.inl ⟨i,inside,member⟩))

 theorem scan_range_root (a : EntryInput) (s : LexState) (start finish : Nat)
    (credit : Credit a s.ntok (finish-start)) :
    ∀ addr, scanWrites a s start finish addr → rootWrites a addr :=
  token_range_root a s.ntok (finish-start) credit.1

#print axioms checked_path
#print axioms token_range_root
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
