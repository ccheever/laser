import S4Shape.Functions
import Validator.Showcase.LexerLeaf.Simple.EmitExec

-- @ref LLP 0002.003#118-s4-the-route — compact the flat helper through a separate constructor certificate.
namespace S4Shape.EmitProof
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open Showcase.FragmentV1.Lexer.Simple
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

def flatLocals : List Local := LaserFragment.fn_933.locals.take 12

def flatCode : Stmt :=
  let ntok := Expr.local "s@989.ntok"
  let check := Check.guard ⟨"lexer.lsr", 51, 5, []⟩ "E_INDEX_OUT_OF_RANGE"
  let cast32 := fun n => Expr.cast .w32 .unsigned (.local n)
  block [
    .ite .skip (Rewrite.eq (.local "s@989.nref") (Rewrite.bits .w64 0)) (block [
      .guard (Rewrite.bin .lt ntok (.len "toks")) ⟨"lexer.lsr", 51, 5, []⟩ "E_INDEX_OUT_OF_RANGE",
      .guard (.inRange .unsigned (.local "begin@948") 0 4294967295) ⟨"lexer.lsr", 51, 26, []⟩ "E_UNWRAP_NONE",
      .store "toks" ntok "start" (cast32 "begin@948") check,
      .guard (.inRange .unsigned (.local "end@961") 0 4294967295) ⟨"lexer.lsr", 52, 24, []⟩ "E_UNWRAP_NONE",
      .store "toks" ntok "end" (cast32 "end@961") check,
      .store "toks" ntok "line" (.local "s@989.line") check,
      .guard (.inRange .unsigned (.local "col@972") 0 16777215) ⟨"lexer.lsr", 54, 29, []⟩ "E_OVERFLOW",
      .store "toks" ntok "col_kind" (Rewrite.bin .or
        (Rewrite.bin .shl (cast32 "col@972") (Rewrite.bits .w64 8)) (.local "kind@937")) check,
      .guard (.safe .add .unsigned ntok (Rewrite.bits .w64 1) 0 9007199254740991) ⟨"lexer.lsr", 55, 5, []⟩ "E_OVERFLOW",
      .assign "s@989.ntok" (Rewrite.bin .add ntok (Rewrite.bits .w64 1))]) .skip,
    .ret []]


/-- This link precedes compaction and does not evaluate the optimizer. -/
theorem flat_raw : Rewrite.emitFlat LaserFragment.fn_933 =
    Rewrite.compact { LaserFragment.fn_933 with body := flatCode } := by rfl

/-- Dead-assignment pruning is the identity when every assigned name is live. -/
theorem prune_preserved (live : List Name) (s : Stmt)
    (keep : ∀ name ∈ Rewrite.writes s, name ∈ live) : Rewrite.prune live s = s := by
  induction s with
  | assign name value =>
    have member := keep name (by simp [Rewrite.writes])
    simp [Rewrite.prune, member]
  | seq first second ih1 ih2 =>
    simp only [Rewrite.prune]
    rw [ih1 (fun name h => keep name (by simp [Rewrite.writes, h])),
      ih2 (fun name h => keep name (by simp [Rewrite.writes, h]))]
  | ite prep cond yes no ihp ihy ihn =>
    simp only [Rewrite.prune]
    rw [ihp (fun name h => keep name (by simp [Rewrite.writes, h])),
      ihy (fun name h => keep name (by simp [Rewrite.writes, h])),
      ihn (fun name h => keep name (by simp [Rewrite.writes, h]))]
  | «while» prep cond ann body ihp ihb =>
    simp only [Rewrite.prune]
    rw [ihp (fun name h => keep name (by simp [Rewrite.writes, h])),
      ihb (fun name h => keep name (by simp [Rewrite.writes, h]))]
  | _ => rfl


def compactParams (fn : Function) : List Name := fn.params.flatMap fun p =>
  match p with | .value n => [n] | .inout ns => ns | _ => []

theorem fold_prune_fixed (params : List Name) (body : Stmt)
    (keep : ∀ name ∈ Rewrite.writes body, name ∈ params) (xs : List Nat) :
    xs.foldl (fun b _ => Rewrite.prune (Rewrite.reads b ++ params) b) body = body := by
  induction xs with
  | nil => rfl
  | cons head tail ih =>
    rw [List.foldl, prune_preserved _ body (fun name h => List.mem_append_right _ (keep name h))]
    exact ih

theorem flat_writes : Rewrite.writes flatCode = ["s@989.ntok"] := by rfl

theorem compact_flat_body :
    (Rewrite.compact { LaserFragment.fn_933 with body := flatCode }).body = flatCode := by
  have keep : ∀ name ∈ Rewrite.writes flatCode, name ∈ compactParams LaserFragment.fn_933 := by
    simp [flat_writes, compactParams, LaserFragment.fn_933]
  simp only [Rewrite.compact, Std.Legacy.Range.forIn_eq_forIn_range',
    List.forIn_pure_yield_eq_foldl]
  change ((List.range' 0 8 1).foldl
    (fun b _ => Rewrite.prune (Rewrite.reads b ++ compactParams LaserFragment.fn_933) b) flatCode) = flatCode
  exact fold_prune_fixed _ _ keep _

theorem flat_body : shapeEmit.body = flatCode := by
  rw [shapeEmit, flat_raw]
  exact compact_flat_body



theorem compact_flat_locals :
    (Rewrite.compact { LaserFragment.fn_933 with body := flatCode }).locals = flatLocals := by
  have keep : ∀ name ∈ Rewrite.writes flatCode, name ∈ compactParams LaserFragment.fn_933 := by
    simp [flat_writes, compactParams, LaserFragment.fn_933]
  simp only [Rewrite.compact, Std.Legacy.Range.forIn_eq_forIn_range',
    List.forIn_pure_yield_eq_foldl]
  change (LaserFragment.fn_933.locals.filter (fun d =>
    (Rewrite.reads ((List.range' 0 8 1).foldl
      (fun b _ => Rewrite.prune (Rewrite.reads b ++ compactParams LaserFragment.fn_933) b) flatCode) ++
     Rewrite.writes ((List.range' 0 8 1).foldl
      (fun b _ => Rewrite.prune (Rewrite.reads b ++ compactParams LaserFragment.fn_933) b) flatCode) ++
     compactParams LaserFragment.fn_933).contains d.name)) = flatLocals
  rw [fold_prune_fixed _ _ keep]
  simp (maxSteps := 50000) [flatCode, block, List.foldr, Rewrite.reads, Rewrite.writes,
    Rewrite.exprNames, Rewrite.eq, Rewrite.bin, Rewrite.bits, compactParams,
    flatLocals, LaserFragment.fn_933]

theorem flat_locals : shapeEmit.locals = flatLocals := by
  rw [shapeEmit, flat_raw]
  exact compact_flat_locals

theorem flat_params : shapeEmit.params = LaserFragment.fn_933.params := by
  rw [shapeEmit, flat_raw]
  simp only [Rewrite.compact, Std.Legacy.Range.forIn_eq_forIn_range',
    List.forIn_pure_yield_eq_foldl]
  rfl

#print axioms flat_body
#print axioms flat_locals

end S4Shape.EmitProof
