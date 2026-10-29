import S6.LexSpans.TokenMemory

/-!
[inferred] The manual newline's grouped shifts and u32 arithmetic are checked
in source evaluation order, using the committed last-token validity bounds.
-- @ref LLP 0002.003.001#8-the-s6-pilot — checked packed-column source arithmetic.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
open RootSplit.Snapshot
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def manualPackedExpr : Surface.Expr := .binary .bitOr
  (.binary .shl (.binary .sub (.binary .add (.group
    (.binary .shr (.field "last" "col_kind") (.num .i53 8))) (.field "last" "end"))
    (.field "last" "start")) (.num .i53 8)) (.num .u32 6)

theorem manual_packed_source (read : machineRead s.context s.loans "last" = .ok (.record (tokenValues token)))
    (hn : a.n ≤ 16777214) (valid : TokenValid a token) :
    ExprPath fullLayouts fullProgram manualPackedExpr s
      (.scalar .u32 (.bits .w32 (recoveredToken token).colKind)) s := by
  have bounds := newline_column_bounds valid
  let packed := token.colKind.toNat
  let en := token.finish.toNat
  let st := token.start.toNat
  have packedBound : packed < 2^32 := token.colKind.isLt
  have enBound : en < 2^32 := token.finish.isLt
  have stBound : st < 2^32 := token.start.isLt
  have colBound : packed/256+en-st ≤ 16777215 := by
    have h := bounds.2.1
    change token.colKind.toNat/256+token.finish.toNat-token.start.toNat ≤ a.n+1 at h
    dsimp only [packed,en,st]
    omega
  have field (name : String) (value : BitVec 32)
      (lookup : getField (.record (tokenValues token)) name = .ok (.scalar .u32 (.bits .w32 value))) :
      ExprPath fullLayouts fullProgram (.field "last" name) s (Val.nat .u32 value.toNat) s := by
    apply ExprPath.field
    simpa only [read,Bind.bind,Except.bind,Val.nat,IntTy.width,Width.bits,BitVec.ofNat_toNat,BitVec.setWidth_eq] using lookup
  have rPacked := field "col_kind" token.colKind rfl
  have rEnd := field "end" token.finish rfl
  have rStart := field "start" token.start rfl
  have shift : checkedBinary .shr (Val.nat .u32 packed) (Val.nat .i53 8) = .ok (Val.nat .u32 (packed/256)) := by
    have raw := unsigned_shr8 (BitVec.ofNat 32 packed)
    rw [shr8_ofNat32 packed packedBound] at raw
    simp [checkedBinary,Val.nat,IntTy.signed,Value.asNat,Surface.lift,Except.mapError,
      Bind.bind,Except.bind,Pure.pure,Except.pure,IntTy.width,IntTy.shiftBits,IntTy.max,
      Width.bits,Nat.mod_eq_of_lt packedBound,raw,
      show packed/256 < 2^32 by omega,
      show (Op.shr != .shr) = false from rfl,
      show (Op.shr != .shl) = true from rfl,
      show (IntTy.u32 != .i53) = true from rfl,
      show (IntTy.i53 != .i53) = false from rfl]
  have shifted := ExprPath.group (ExprPath.binary rPacked (ExprPath.num (k := .i53) (n := 8) (by decide)) rfl rfl shift)
  have added := ExprPath.nat_binary (op := .add) (x := packed/256) (y := en)
    (v := Val.nat .u32 (packed/256+en)) shifted rEnd rfl rfl
    (by change packed/256 < 2^32; omega) enBound
    (by simp [show packed/256+en ≤ 4294967295 by have h := bounds.2.2; change packed/256+en ≤ 2*a.n+1 at h; omega,IntTy.max])
  have subtracted := ExprPath.nat_binary (op := .sub) (x := packed/256+en) (y := st)
    (v := Val.nat .u32 (packed/256+en-st)) added rStart rfl rfl
    (by change packed/256+en < 2^32; have h := bounds.2.2; change packed/256+en ≤ 2*a.n+1 at h; omega) stBound
    (by simp [show st ≤ packed/256+en by have h := valid.1; change st ≤ en at h; omega])
  have shl := ExprPath.binary (result := Val.nat .u32 (256*(packed/256+en-st)))
    subtracted (ExprPath.num (k := .i53) (n := 8) (by decide)) rfl rfl
    ((u32_shift8_range (packed/256+en-st) (by omega)).trans (by simp [show (packed/256+en-st)*256 ≤ 4294967295 by omega]))
  have hpack := (BitVec.ofNat 32 (256*(packed/256+en-st)) ||| BitVec.ofNat 32 6).isLt
  have hpack' : 256*(packed/256+en-st) % 4294967296 ||| 6 % 4294967296 ≤ 4294967295 := by
    simp only [BitVec.toNat_or,BitVec.toNat_ofNat,Nat.reducePow] at hpack
    omega
  have pack : checkedBinary .bitOr (Val.nat .u32 (256*(packed/256+en-st))) (Val.nat .u32 6) =
      .ok (.scalar .u32 (.bits .w32 (BitVec.ofNat 32 (256*(packed/256+en-st)) ||| BitVec.ofNat 32 6))) := by
    simp [checkedBinary,IntTy.signed,Val.nat,Value.asNat,Surface.lift,Except.mapError,
      Bind.bind,Except.bind,Pure.pure,Except.pure,IntTy.width,IntTy.max,Width.bits,
      Hoare.unsigned_or32,hpack',show (IntTy.u32 != .u32) = false from rfl]
  exact ExprPath.binary shl (ExprPath.num (k := .u32) (n := 6) (by decide)) rfl rfl pack

#print axioms manual_packed_source
end S6.LexSpans
