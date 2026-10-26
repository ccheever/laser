import S4Shape.EmitCode
import S4Shape.IdentTables

-- @ref LLP 0002.003#118-s4-the-route — separate a small constructor certificate from the remaining table-loop proof.
namespace S4Shape.IdentProof
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open EmitProof
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option linter.unusedSimpArgs false

def identAnn : LoopAnn :=
  ⟨"shape_ident",[⟨Rewrite.bin .le (.local "i@857") (.local "limit@824"),{}⟩],
    Rewrite.bin .sub (.local "limit@824") (.local "i@857"),{},[],[],[]⟩

def identBody : Stmt :=
  let i := Expr.local "i@857"
  let check := Check.guard ⟨"scan.lsr",41,28,[]⟩ "E_INDEX_OUT_OF_RANGE"
  block [
    .load "$shapeByte" "b" i "value" check,
    .load "$shapeClass" "$shapeClassTable" (.cast .w64 .unsigned (.local "$shapeByte")) "value" check,
    .ite .skip (Rewrite.eq (.local "$shapeClass") (Rewrite.bits .w8 0)) (block [
      .ite .skip (Rewrite.eq (.local "$shapeByte") (Rewrite.bits .w8 45)) (block [
        .call ["$shapeNext"] "at" [.buffer "b",.value (Rewrite.bin .add i (Rewrite.bits .w64 1))] {},
        .load "$shapeClass" "$shapeLetterTable" (.cast .w64 .unsigned (.local "$shapeNext")) "value" check,
        .ite .skip (Rewrite.eq (.local "$shapeClass") (Rewrite.bits .w8 0)) .breakLoop .skip]) .breakLoop]) .skip,
    .assign "i@857" (Rewrite.bin .add i (Rewrite.bits .w64 1))]

def identCode : Stmt := block [
  .assign "i@857" (.local "start@811"),
  .while .skip (Rewrite.bin .lt (.local "i@857") (.local "limit@824")) identAnn identBody,
  .ret [.local "i@857"]]

def addedLocals : List Local :=
  [⟨"$shapeByte",.int .w8 .unsigned,"$shapeByte"⟩,
   ⟨"$shapeClass",.int .w8 .unsigned,"$shapeClass"⟩,
   ⟨"$shapeNext",.int .w8 .unsigned,"$shapeNext"⟩]

def identRaw : Function := { LaserFragment.fn_945 with
  body := identCode, locals := LaserFragment.fn_945.locals ++ addedLocals }

def identLocals : List Local :=
  [⟨"start@811",.int .w64 .unsigned .size,"start@811"⟩,
   ⟨"limit@824",.int .w64 .unsigned .size,"limit@824"⟩,
   ⟨"i@857",.int .w64 .unsigned .size,"i@857"⟩] ++ addedLocals

theorem ident_raw : Rewrite.identTable LaserFragment.fn_945 = Rewrite.compact identRaw := by rfl

private theorem prune_ident :
    Rewrite.prune (Rewrite.reads identCode ++ compactParams identRaw) identCode = identCode := by
  apply prune_preserved
  intro name member
  simp only [identCode,identBody,block,List.foldr,Rewrite.writes,List.mem_append,
    List.mem_cons,List.mem_nil_iff,or_false,false_or,or_assoc] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl <;>
    simp [identCode,identBody,identAnn,block,Rewrite.reads,Rewrite.exprNames,
      Rewrite.eq,Rewrite.bin,Rewrite.bits,compactParams,identRaw,LaserFragment.fn_945]

private theorem fold_ident (xs : List Nat) :
    xs.foldl (fun b _ => Rewrite.prune (Rewrite.reads b ++ compactParams identRaw) b) identCode = identCode := by
  induction xs with
  | nil => rfl
  | cons head tail ih => rw [List.foldl,prune_ident]; exact ih

theorem ident_body : shapeIdent.body = identCode := by
  rw [shapeIdent,ident_raw]
  simp only [Rewrite.compact,Std.Legacy.Range.forIn_eq_forIn_range',List.forIn_pure_yield_eq_foldl]
  change ((List.range' 0 8 1).foldl
    (fun b _ => Rewrite.prune (Rewrite.reads b ++ compactParams identRaw) b) identCode) = identCode
  exact fold_ident _

theorem ident_locals : shapeIdent.locals = identLocals := by
  rw [shapeIdent,ident_raw]
  simp only [Rewrite.compact,Std.Legacy.Range.forIn_eq_forIn_range',List.forIn_pure_yield_eq_foldl]
  change (identRaw.locals.filter (fun d =>
    (Rewrite.reads ((List.range' 0 8 1).foldl
      (fun b _ => Rewrite.prune (Rewrite.reads b ++ compactParams identRaw) b) identCode) ++
     Rewrite.writes ((List.range' 0 8 1).foldl
      (fun b _ => Rewrite.prune (Rewrite.reads b ++ compactParams identRaw) b) identCode) ++
     compactParams identRaw).contains d.name)) = identLocals
  rw [fold_ident]
  simp (maxSteps := 50000) [identCode,identBody,identAnn,identRaw,identLocals,addedLocals,
    block,Rewrite.reads,Rewrite.exprNames,Rewrite.writes,Rewrite.eq,Rewrite.bin,Rewrite.bits,
    compactParams,LaserFragment.fn_945]

theorem ident_params : shapeIdent.params = LaserFragment.fn_945.params := by
  rw [shapeIdent,ident_raw]
  simp only [Rewrite.compact,Std.Legacy.Range.forIn_eq_forIn_range',List.forIn_pure_yield_eq_foldl]
  rfl

theorem ident_name : shapeIdent.name = "ident_end" := by
  rw [shapeIdent,ident_raw]
  simp only [Rewrite.compact,Std.Legacy.Range.forIn_eq_forIn_range',List.forIn_pure_yield_eq_foldl]
  rfl

#print axioms ident_body
#print axioms ident_locals
end S4Shape.IdentProof
