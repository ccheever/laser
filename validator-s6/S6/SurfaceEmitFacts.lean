import S6.SurfaceEmit

-- @ref LLP 0002.003#4-sequence-gates-and-cost — source conversion and packed u32 elaborations.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Surface
open Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

/-- This is generic in the source expression and state, including a failed
range guard. The emitter's literal shift count is eight. -/
theorem u32_shift8_range (n : Nat) (hn : n < 2^32) :
    checkedBinary .shl (Val.nat .u32 n) (Val.nat .i53 8) =
      if n*256 ≤ 4294967295 then .ok (Val.nat .u32 (256*n)) else .error (.trap "E_OVERFLOW") := by
  by_cases h : n*256 ≤ 4294967295
  all_goals simp [h,checkedBinary,IntTy.signed,Val.nat,Value.asNat,Surface.lift,Except.mapError,
    Bind.bind,Except.bind,Pure.pure,Except.pure,IntTy.width,IntTy.shiftBits,IntTy.max,Width.bits,
    Nat.mod_eq_of_lt hn,Nat.mul_comm,show (Op.shl != .shl) = false from rfl]
  all_goals rfl

theorem conversion_eval (ctx : Surface.Context) (name : String) (n fuel : Nat)
    (read : ctx.read name = .ok (Val.nat .size n)) (hn64 : n < 2^64) (hn32 : n ≤ 4294967295) :
    Surface.eval layouts predicates (fuel+3) ctx (conversion name) =
      .ok (.scalar .u32 (.bits .w32 (BitVec.ofNat 32 n))) := by
  have v : Surface.eval layouts predicates (fuel+1) ctx (.var name) = .ok (Val.nat .size n) := read
  have integer : (Val.nat .size n).asNat = .ok n := by
    simp [Val.nat,Val.asNat,Value.asNat,IntTy.width,Width.bits,Nat.mod_eq_of_lt hn64]; rfl
  exact (scalar_option v integer).trans (by simp [IntTy.max,hn32])

theorem packed_eval (a : EntryInput) (heap : State) (s : LexState) (kind begin finish col fuel : Nat)
    (hc : col ≤ 16777215) :
    Surface.eval layouts predicates (fuel+10) (emitContext a heap s kind begin finish col)
      (.binary .bitOr (.binary .shl (conversion "col") (.num .i53 8)) (.var "kind")) =
      .ok (.scalar .u32 (.bits .w32 (BitVec.ofNat 32 (256*col) ||| BitVec.ofNat 32 kind))) := by
  let ctx := emitContext a heap s kind begin finish col
  have convert : Surface.eval layouts predicates (fuel+8) ctx (conversion "col") =
      .ok (.scalar .u32 (.bits .w32 (BitVec.ofNat 32 col))) :=
    conversion_eval ctx "col" col (fuel+5) (by rfl) (by omega) (by omega)
  have shift : Surface.eval layouts predicates (fuel+9) ctx
      (.binary .shl (conversion "col") (.num .i53 8)) = .ok (Val.nat .u32 (256*col)) := by
    rw [Surface.eval,convert]
    simp only [Surface.eval,show 8 ≤ IntTy.i53.max from by decide,↓reduceIte,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
    exact (u32_shift8_range col (by omega)).trans (by simp [show col*256 ≤ 4294967295 by omega])
    all_goals intro impossible; cases impossible
  change Surface.eval layouts predicates (fuel+10) ctx _ = _
  rw [Surface.eval,shift]
  have hpack := (BitVec.ofNat 32 (256*col) ||| BitVec.ofNat 32 kind).isLt
  have hpack' : 256*col % 4294967296 ||| kind % 4294967296 ≤ 4294967295 := by
    simp only [BitVec.toNat_or,BitVec.toNat_ofNat,Nat.reducePow] at hpack
    omega
  simp [Surface.eval,ctx,emitContext,Surface.Context.read,checkedBinary,IntTy.signed,Val.nat,Value.asNat,
    Surface.lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure,
    IntTy.width,IntTy.max,Width.bits,Option.toExcept,List.find?,unsigned_or32,hpack',
    show (IntTy.u32 != .u32) = false from rfl]
  all_goals intro impossible; cases impossible

#print axioms u32_shift8_range
end S6.Pilot
