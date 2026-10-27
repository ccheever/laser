import S6.SurfaceLemmas
import Validator.Showcase.LexerLeaf.Scanners.IdentEnd

/-!
[inferred] Source-side identifier facts; all reads use the caller's byte heap.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — shared source and entry bounds.
-/
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Surface
open Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

def sourceBuffer (a : EntryInput) : Buffer := ⟨"b","b",.source,a.source,a.n+64,"u8",false⟩
def layouts : List Layout := [sourceLayout,tokenLayout]

/-- Cells and producer trace are private; the common byte heap and initialized
predicate are retained. This is an observation projection, not an IR execution. -/
def heapView (s : State) : State := { mem := s.mem, initialized := s.initialized }

def identContext (a : EntryInput) (s : State) (start limit cursor : Nat) : Surface.Context :=
  ⟨[("i",Val.nat .size cursor),("start",Val.nat .size start),("limit",Val.nat .size limit)],
    [sourceBuffer a],heapView s,[]⟩

theorem element_read (a : EntryInput) (c : Surface.Context) (index : Nat)
    (buf : c.buffer "b" = .ok (sourceBuffer a)) (hi : index < a.n+64)
    (nowrap : a.source.toNat + (a.n+64) ≤ 2^64)
    (initialized : c.heap.initialized (a.source+BitVec.ofNat 64 index) = true) :
    readElement layouts c "b" index =
      .ok (.scalar .u8 (.bits .w8 (c.heap.mem (a.source+BitVec.ofNat 64 index)))) := by
  have ix : index < 2^64 := by omega
  have addr : BitVec.ofNat 64 (a.source.toNat+index) = a.source+BitVec.ofNat 64 index := by
    simp only [BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  have bound : a.source.toNat+index ≤ 18446744073709551615 := by omega
  have access : address layouts c "b" index "value" false =
      .ok (sourceBuffer a, ⟨"value",0,.int .w8 .unsigned⟩,
        a.source+BitVec.ofNat 64 index) := by
    simp [address,memoryProgram,buf,accessAddress,lift,Bind.bind,Except.bind,Pure.pure,Except.pure,
      Except.mapError,Frame.buffer,sourceBuffer,layouts,
      Validator.Showcase.FragmentV1.Program.layout,sourceLayout,
      Layout.valid,Ty.valid,Option.toExcept,List.find?,Nat.mod_one,bound,
      Validator.Showcase.FragmentV1.eval,Value.asNat,Ty.bytes,Width.bits,
      Nat.mod_eq_of_lt ix,hi,nowrap,addr,initialized,initializedRange]
    rfl
  simp only [readElement,access,Bind.bind,Except.bind,Pure.pure,Except.pure,
    Hoare.Symbolic.read_byte]

theorem letter_body_eval (ctx : Surface.Context) (n fuel : Nat) (hn : n < 256) :
    Surface.eval layouts predicates (fuel+8)
      {ctx with locals := [("c",Val.nat .u8 n)]} letterExpr = .ok (.bool (letterByte n)) := by
  change Surface.eval layouts predicates (fuel+8)
    {ctx with locals := [("c",Val.nat .u8 n)]}
    (.binary .orElse
      (.binary .andThen (.binary .ge (.var "c") (.num .u8 65)) (.binary .le (.var "c") (.num .u8 90)))
      (.binary .andThen (.binary .ge (.var "c") (.num .u8 97)) (.binary .le (.var "c") (.num .u8 122)))) = _
  by_cases h0 : 65 ≤ n <;> by_cases h1 : n ≤ 90 <;>
    by_cases h2 : 97 ≤ n <;> by_cases h3 : n ≤ 122 <;>
    simp [Surface.eval,Surface.Context.read,checkedBinary,IntTy.signed,Val.nat,Value.asNat,
      Surface.lift,Bind.bind,Except.bind,Pure.pure,Except.pure,Except.mapError,
      IntTy.width,IntTy.max,Width.bits,Option.toExcept,List.find?,Val.asBool,
      show (IntTy.u8 != .u8) = false from rfl,Nat.mod_eq_of_lt hn,letterByte,h0,h1,h2,h3]

theorem digit_body_eval (ctx : Surface.Context) (n fuel : Nat) (hn : n < 256) :
    Surface.eval layouts predicates (fuel+8)
      {ctx with locals := [("c",Val.nat .u8 n)]} digitExpr = .ok (.bool (digitByte n)) := by
  change Surface.eval layouts predicates (fuel+8)
    {ctx with locals := [("c",Val.nat .u8 n)]}
    (.binary .andThen (.binary .ge (.var "c") (.num .u8 48))
      (.binary .le (.var "c") (.num .u8 57))) = _
  by_cases h0 : 48 ≤ n <;> by_cases h1 : n ≤ 57 <;>
    simp [Surface.eval,Surface.Context.read,checkedBinary,IntTy.signed,Val.nat,Value.asNat,
      Surface.lift,Bind.bind,Except.bind,Pure.pure,Except.pure,Except.mapError,
      IntTy.width,IntTy.max,Width.bits,Option.toExcept,List.find?,Val.asBool,
      show (IntTy.u8 != .u8) = false from rfl,Nat.mod_eq_of_lt hn,digitByte,h0,h1]

theorem letter_call_eval (ctx : Surface.Context) (actual : Surface.Expr) (n fuel : Nat)
    (hn : n < 256) (value : Surface.eval layouts predicates (fuel+8) ctx actual = .ok (Val.nat .u8 n)) :
    Surface.eval layouts predicates (fuel+9) ctx (.call "letter" [actual]) =
      .ok (.bool (letterByte n)) := by
  rw [show fuel+9 = (fuel+8)+1 by omega]
  rw [predicate_expansion (fn := letter) (arg := "c") (ty := .int .u8)
    (rhs := letterExpr) (by rfl) rfl rfl value]
  exact letter_body_eval ctx n fuel hn

theorem digit_call_eval (ctx : Surface.Context) (actual : Surface.Expr) (n fuel : Nat)
    (hn : n < 256) (value : Surface.eval layouts predicates (fuel+8) ctx actual = .ok (Val.nat .u8 n)) :
    Surface.eval layouts predicates (fuel+9) ctx (.call "digit" [actual]) =
      .ok (.bool (digitByte n)) := by
  rw [show fuel+9 = (fuel+8)+1 by omega]
  rw [predicate_expansion (fn := digit) (arg := "c") (ty := .int .u8)
    (rhs := digitExpr) (by rfl) rfl rfl value]
  exact digit_body_eval ctx n fuel hn

theorem word_body_eval (ctx : Surface.Context) (n fuel : Nat) (hn : n < 256) :
    Surface.eval layouts predicates (fuel+16)
      {ctx with locals := [("c",Val.nat .u8 n)]} wordExpr = .ok (.bool (wordByte n)) := by
  change Surface.eval layouts predicates (fuel+16)
    {ctx with locals := [("c",Val.nat .u8 n)]}
    (.binary .orElse (.binary .orElse (.call "letter" [.var "c"]) (.call "digit" [.var "c"]))
      (.binary .eq (.var "c") (.num .u8 95))) = _
  let bound := {ctx with locals := [("c",Val.nat .u8 n)]}
  have value (k : Nat) : Surface.eval layouts predicates (k+1) bound (.var "c") =
      .ok (Val.nat .u8 n) := by
    simp [Surface.eval,bound,Surface.Context.read,List.find?]
    rfl
  have hl : Surface.eval layouts predicates (fuel+14) bound (.call "letter" [.var "c"]) =
      .ok (.bool (letterByte n)) := by
    exact letter_call_eval bound (.var "c") n (fuel+5) hn (value (fuel+12))
  have hd : Surface.eval layouts predicates (fuel+14) bound (.call "digit" [.var "c"]) =
      .ok (.bool (digitByte n)) := by
    exact digit_call_eval bound (.var "c") n (fuel+5) hn (value (fuel+12))
  have hleft : Surface.eval layouts predicates (fuel+15) bound
      (.binary .orElse (.call "letter" [.var "c"]) (.call "digit" [.var "c"])) =
      .ok (.bool (letterByte n || digitByte n)) := by
    rw [show fuel+15 = (fuel+14)+1 by omega,short_circuit_or hl]
    cases h : letterByte n <;>
      simp [h,hd,Surface.lift,Val.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure,Except.mapError]
  have heq : Surface.eval layouts predicates (fuel+15) bound
      (.binary .eq (.var "c") (.num .u8 95)) = .ok (.bool (n == 95)) := by
    simp [Surface.eval,bound,Surface.Context.read,checkedBinary,IntTy.signed,Val.nat,Value.asNat,
      Surface.lift,Bind.bind,Except.bind,Pure.pure,Except.pure,Except.mapError,
      IntTy.width,IntTy.max,Width.bits,Option.toExcept,List.find?,Val.asBool,
      show (IntTy.u8 != .u8) = false from rfl,Nat.mod_eq_of_lt hn]
  change Surface.eval layouts predicates (fuel+16) bound _ = _
  rw [show fuel+16 = (fuel+15)+1 by omega,short_circuit_or hleft]
  cases h : letterByte n || digitByte n <;>
    simp [h,heq,wordByte,Surface.lift,Val.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure,Except.mapError]

theorem word_call_eval (ctx : Surface.Context) (actual : Surface.Expr) (n fuel : Nat)
    (hn : n < 256) (value : Surface.eval layouts predicates (fuel+16) ctx actual = .ok (Val.nat .u8 n)) :
    Surface.eval layouts predicates (fuel+17) ctx (.call "word" [actual]) =
      .ok (.bool (wordByte n)) := by
  rw [show fuel+17 = (fuel+16)+1 by omega]
  rw [predicate_expansion (fn := word) (arg := "c") (ty := .int .u8)
    (rhs := wordExpr) (by rfl) rfl rfl value]
  exact word_body_eval ctx n fuel hn

theorem at_call_eval (a : EntryInput) (ctx : Surface.Context) (barg iarg : Surface.Expr)
    (n fuel : Nat) (hn : n < 2^64) (ha : a.n ≤ 16777214)
    (bval : Surface.eval layouts predicates (fuel+8) ctx barg = .ok (.buffer (sourceBuffer a)))
    (ival : Surface.eval layouts predicates (fuel+8) ctx iarg = .ok (Val.nat .size n))
    (nowrap : a.source.toNat + (a.n+64) ≤ 2^64)
    (initialized : ∀ i, i < a.n+64 → ctx.heap.initialized (a.source+BitVec.ofNat 64 i) = true)
    (unreserved : ctx.reservations = []) :
    Surface.eval layouts predicates (fuel+9) ctx (.call "at" [barg,iarg]) =
      .ok (Val.nat .u8 (if n < a.n+64 then byteAt a ctx.heap.mem n else 0)) := by
  let callee : Surface.Context := {ctx with locals := [("b",.buffer (sourceBuffer a)),("i",Val.nat .size n)]}
  have buf : callee.buffer "b" = .ok (sourceBuffer a) := by
    simp [callee,Surface.Context.buffer,Surface.Context.read,unreserved,List.find?,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
  have read (h : n < a.n+64) := element_read a callee n buf h nowrap (initialized n h)
  have call := pure_call_branch (layouts := layouts) (p := predicates) (fuel := fuel+8)
    (c := ctx) (name := "at") (fn := atFn) (args := [barg,iarg])
    (vs := [.buffer (sourceBuffer a),Val.nat .size n])
    (by rfl) (by simp [bval,ival,Bind.bind,Except.bind,Pure.pure,Except.pure]) rfl rfl rfl
  rw [show fuel+9 = (fuel+8)+1 by omega,call]
  have test : Surface.eval layouts predicates (fuel+8) callee
      (.binary .lt (.var "i") (.len "b")) = .ok (.bool (n < a.n+64)) := by
    simp [Surface.eval,callee,Surface.Context.read,Surface.Context.buffer,checkedBinary,IntTy.signed,
      Val.nat,Value.asNat,Surface.lift,Bind.bind,Except.bind,Pure.pure,Except.pure,
      Except.mapError,IntTy.width,IntTy.max,Width.bits,Option.toExcept,List.find?,
      sourceBuffer,unreserved,show (IntTy.size != .size) = false from rfl,Nat.mod_eq_of_lt hn,
      show a.n+64 ≤ 9007199254740991 by omega,
      Nat.mod_eq_of_lt (show a.n+64 < 2^64 by omega)]
  have index : Surface.eval layouts predicates (fuel+8) callee (.var "i") = .ok (Val.nat .size n) := rfl
  have load (h : n < a.n+64) : Surface.eval layouts predicates (fuel+8) callee
      (.index "b" (.var "i")) = .ok (Val.nat .u8 (byteAt a ctx.heap.mem n)) := by
    have fetch := read h
    have nat : (Val.nat .size n).asNat = .ok n := by
      simp [Val.nat,Val.asNat,Value.asNat,IntTy.width,Width.bits,Nat.mod_eq_of_lt hn]; rfl
    have vi : Surface.eval layouts predicates (fuel+7) callee (.var "i") = .ok (Val.nat .size n) := rfl
    rw [Surface.eval,vi]
    simp only [nat,Surface.lift,Except.mapError,Bind.bind,Except.bind,
      Pure.pure,Except.pure,fetch]
    simp only [Val.nat,IntTy.width,byteAt,Width.bits,BitVec.ofNat_toNat,BitVec.setWidth_eq]
    rfl
  change (do
    let v ← Surface.eval layouts predicates (fuel+8) callee (.binary .lt (.var "i") (.len "b"))
    if ← Surface.lift v.asBool then Surface.eval layouts predicates (fuel+8) callee (.index "b" (.var "i"))
    else Surface.eval layouts predicates (fuel+8) callee (.num .u8 0)) = _
  rw [test]
  by_cases h : n < a.n+64
  · simp [h,load h,Val.asBool,Surface.lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure]
  · simp [h,Surface.eval,Val.asBool,Surface.lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure,IntTy.max]

end S6.Pilot
