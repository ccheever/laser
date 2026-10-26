import S4Shape.EmitCode
import S4Shape.V2.Local

-- @ref LLP 0002.003#118-s4-the-route — certify the five-local, pool-free identifier constructor.
namespace S4Shape.V2.IdentProof
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open EmitProof
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option linter.unusedSimpArgs false

def identAnn : LoopAnn :=
  ⟨"shape_ident",[⟨Rewrite.bin .le (.local "i@857") (.local "limit@824"),{}⟩],
    Rewrite.bin .sub (.local "limit@824") (.local "i@857"),{},[],[],[]⟩

def letterExpr (b : Expr) : Expr := .orElse
  (.andThen (Rewrite.bin .le (Rewrite.bits .w8 65) b) (Rewrite.bin .le b (Rewrite.bits .w8 90)))
  (.andThen (Rewrite.bin .le (Rewrite.bits .w8 97) b) (Rewrite.bin .le b (Rewrite.bits .w8 122)))

def wordExpr (b : Expr) : Expr := .orElse (letterExpr b) (.orElse
  (.andThen (Rewrite.bin .le (Rewrite.bits .w8 48) b) (Rewrite.bin .le b (Rewrite.bits .w8 57)))
  (Rewrite.eq b (Rewrite.bits .w8 95)))

def identBody : Stmt :=
  let i := Expr.local "i@857"
  let check := Check.guard ⟨"scan.lsr",41,28,[]⟩ "E_INDEX_OUT_OF_RANGE"
  block [
    .load "$shapeByte" "b" i "value" check,
    .ite .skip (.boolNot (wordExpr (.local "$shapeByte"))) (block [
      .ite .skip (Rewrite.eq (.local "$shapeByte") (Rewrite.bits .w8 45)) (block [
        .call ["$shapeNext"] "at" [.buffer "b",.value (Rewrite.bin .add i (Rewrite.bits .w64 1))] {},
        .ite .skip (.boolNot (letterExpr (.local "$shapeNext"))) .breakLoop .skip]) .breakLoop]) .skip,
    .assign "i@857" (Rewrite.bin .add i (Rewrite.bits .w64 1))]

def identCode : Stmt := block [
  .assign "i@857" (.local "start@811"),
  .while .skip (Rewrite.bin .lt (.local "i@857") (.local "limit@824")) identAnn identBody,
  .ret [.local "i@857"]]

def addedLocals : List Local :=
  [⟨"$shapeByte",.int .w8 .unsigned,"$shapeByte"⟩,
   ⟨"$shapeNext",.int .w8 .unsigned,"$shapeNext"⟩]

def identRaw : Function := { LaserFragment.fn_945 with
  body := identCode, locals := LaserFragment.fn_945.locals ++ addedLocals }

def identLocals : List Local :=
  [⟨"start@811",.int .w64 .unsigned .size,"start@811"⟩,
   ⟨"limit@824",.int .w64 .unsigned .size,"limit@824"⟩,
   ⟨"i@857",.int .w64 .unsigned .size,"i@857"⟩] ++ addedLocals

theorem ident_raw : Rewrite.identRange LaserFragment.fn_945 = Rewrite.compact identRaw := by rfl

theorem ident_body : shapeIdent.body = identCode := rfl

theorem ident_locals : shapeIdent.locals = identLocals := rfl

theorem ident_params : shapeIdent.params = LaserFragment.fn_945.params := rfl

theorem ident_name : shapeIdent.name = "ident_end" := rfl

theorem ident_local_count : shapeIdent.locals.length = 5 := by rw [ident_locals]; rfl

#print axioms ident_body
#print axioms ident_locals
end S4Shape.V2.IdentProof
