import S6.SurfaceIdent

-- @ref LLP 0002.003#4-sequence-gates-and-cost — source-order condition preparation for S6.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Surface
open Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple
open Validator.Showcase.FragmentV1.Lexer.Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

variable {a : EntryInput} {ir : Config} {start limit cursor : Nat}

theorem ident_index_eval (source : Source a ir) (hc : cursor ≤ a.n) (fuel : Nat) :
    Surface.eval layouts predicates (fuel+2) (identContext a ir.state start limit cursor)
      (.index "b" (.var "i")) = .ok (Val.nat .u8 (byteAt a ir.state.mem cursor)) := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  have hc64 : cursor < 2^64 := by omega
  let ctx := identContext a ir.state start limit cursor
  have read := element_read a ctx cursor (by rfl) (by omega) (source_nowrap source)
    (source_initialized source cursor (by omega))
  have vi : Surface.eval layouts predicates (fuel+1) ctx (.var "i") = .ok (Val.nat .size cursor) := rfl
  have nat : (Val.nat .size cursor).asNat = .ok cursor := by
    simp [Val.nat,Val.asNat,Value.asNat,IntTy.width,Width.bits,Nat.mod_eq_of_lt hc64]; rfl
  change Surface.eval layouts predicates (fuel+2) ctx _ = _
  rw [Surface.eval,vi]
  simp only [nat,Surface.lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure,read]
  simp only [Val.nat,IntTy.width,byteAt,Width.bits,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  rfl

theorem ident_add_eval (source : Source a ir) (hc : cursor ≤ a.n) (fuel : Nat) :
    Surface.eval layouts predicates (fuel+3) (identContext a ir.state start limit cursor)
      (.binary .add (.var "i") (.num .size 1)) = .ok (Val.nat .size (cursor+1)) := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  simp [Surface.eval,identContext,Surface.Context.read,checkedBinary,IntTy.signed,Val.nat,Value.asNat,
    Surface.lift,Bind.bind,Except.bind,Pure.pure,Except.pure,Except.mapError,
    IntTy.width,IntTy.max,Width.bits,Option.toExcept,List.find?,Val.asBool,
    show (IntTy.size != .size) = false from rfl,
    Nat.mod_eq_of_lt (show cursor < 2^64 by omega),show cursor+1 ≤ 9007199254740991 by omega]

theorem ident_condition_eval (source : Source a ir) (hc : cursor ≤ limit) (hl : limit ≤ a.n)
    (fuel : Nat) :
    Surface.eval layouts predicates (fuel+40) (identContext a ir.state start limit cursor)
      identCondition = .ok (.bool (identAdmit a ir.state.mem cursor limit)) := by
  let ctx := identContext a ir.state start limit cursor
  have hn : a.n ≤ 16777214 := source.1.1.1
  have hc64 : cursor < 2^64 := by omega
  have hl64 : limit < 2^64 := by omega
  have hbyte : byteAt a ir.state.mem cursor < 256 := (ir.state.mem _).isLt
  have hnextbyte : byteAt a ir.state.mem (cursor+1) < 256 := (ir.state.mem _).isLt
  have hword : Surface.eval layouts predicates (fuel+37) ctx
      (.call "word" [.index "b" (.var "i")]) = .ok (.bool (wordByte (byteAt a ir.state.mem cursor))) := by
    exact word_call_eval ctx _ _ (fuel+20) hbyte (ident_index_eval source (by omega) (fuel+34))
  have heq : Surface.eval layouts predicates (fuel+36) ctx
      (.binary .eq (.index "b" (.var "i")) (.num .u8 45)) =
      .ok (.bool (byteAt a ir.state.mem cursor == 45)) := by
    rw [Surface.eval,ident_index_eval source (by omega) (fuel+33)]
    simp [Surface.eval,checkedBinary,IntTy.signed,Val.nat,Value.asNat,Surface.lift,
      Bind.bind,Except.bind,Pure.pure,Except.pure,Except.mapError,IntTy.width,IntTy.max,
      Width.bits,show (IntTy.u8 != .u8) = false from rfl,Nat.mod_eq_of_lt hbyte]
    all_goals intro impossible; cases impossible
  have hat : Surface.eval layouts predicates (fuel+35) ctx
      (.call "at" [.var "b",.binary .add (.var "i") (.num .size 1)]) =
      .ok (Val.nat .u8 (byteAt a ir.state.mem (cursor+1))) := by
    have result := at_call_eval a ctx (.var "b") (.binary .add (.var "i") (.num .size 1))
      (cursor+1) (fuel+26) (by omega) hn (by rfl)
      (ident_add_eval source (by omega) (fuel+31)) (source_nowrap source)
      (source_initialized source) (by rfl)
    simpa only [show cursor+1 < a.n+64 by omega,ite_true,ctx,identContext,heapView] using result
  have hletter : Surface.eval layouts predicates (fuel+36) ctx
      (.call "letter" [.call "at" [.var "b",.binary .add (.var "i") (.num .size 1)]]) =
      .ok (.bool (letterByte (byteAt a ir.state.mem (cursor+1)))) :=
    letter_call_eval ctx _ _ (fuel+27) hnextbyte hat
  have hand : Surface.eval layouts predicates (fuel+37) ctx
      (.binary .andThen (.binary .eq (.index "b" (.var "i")) (.num .u8 45))
        (.call "letter" [.call "at" [.var "b",.binary .add (.var "i") (.num .size 1)]])) =
      .ok (.bool ((byteAt a ir.state.mem cursor == 45) && letterByte (byteAt a ir.state.mem (cursor+1)))) := by
    rw [show fuel+37=(fuel+36)+1 by omega,short_circuit_and heq]
    cases h : (byteAt a ir.state.mem cursor == 45) <;>
      simp [h,hletter,Surface.lift,Val.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure,Except.mapError]
  have hor : Surface.eval layouts predicates (fuel+38) ctx
      (.binary .orElse (.call "word" [.index "b" (.var "i")])
        (.binary .andThen (.binary .eq (.index "b" (.var "i")) (.num .u8 45))
          (.call "letter" [.call "at" [.var "b",.binary .add (.var "i") (.num .size 1)]]))) =
      .ok (.bool (wordByte (byteAt a ir.state.mem cursor) ||
        ((byteAt a ir.state.mem cursor == 45) && letterByte (byteAt a ir.state.mem (cursor+1))))) := by
    rw [show fuel+38=(fuel+37)+1 by omega,short_circuit_or hword]
    cases h : wordByte (byteAt a ir.state.mem cursor) <;>
      simp [h,hand,Surface.lift,Val.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure,Except.mapError]
  have hleft : Surface.eval layouts predicates (fuel+39) ctx
      (.binary .lt (.var "i") (.var "limit")) = .ok (.bool (cursor < limit)) := by
    simp [Surface.eval,ctx,identContext,Surface.Context.read,checkedBinary,IntTy.signed,Val.nat,Value.asNat,
      Surface.lift,Bind.bind,Except.bind,Pure.pure,Except.pure,Except.mapError,
      IntTy.width,IntTy.max,Width.bits,Option.toExcept,List.find?,
      show (IntTy.size != .size) = false from rfl,Nat.mod_eq_of_lt hc64,Nat.mod_eq_of_lt hl64]
  change Surface.eval layouts predicates (fuel+40) ctx
    (.binary .andThen (.binary .lt (.var "i") (.var "limit")) (.group identTail)) = _
  rw [show fuel+40=(fuel+39)+1 by omega,short_circuit_and hleft]
  have hgroup : Surface.eval layouts predicates (fuel+39) ctx (.group identTail) =
      .ok (.bool (wordByte (byteAt a ir.state.mem cursor) ||
        ((byteAt a ir.state.mem cursor == 45) && letterByte (byteAt a ir.state.mem (cursor+1))))) := hor
  cases h : decide (cursor < limit) <;>
    simp [h,hgroup,identAdmit,Surface.lift,Val.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure,Except.mapError]

end S6.Pilot
