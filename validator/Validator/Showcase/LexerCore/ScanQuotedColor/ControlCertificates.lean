import Validator.Showcase.LexerCore.ScanQuotedColor.QuoteCode

/-!
[inferred] Small expression and control certificates bound each kernel reduction.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compositional quote-body execution.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

 theorem control_ite (prep : execControl atom locals ro lens env p = .ok (env',.normal))
    (test : Symbolic.eval env' lens e = .ok (.bool b))
    (branch : execControl atom locals ro lens env' (if b then t else f) = .ok result) :
    execControl atom locals ro lens env (.ite p e t f) = .ok result := by
  cases b <;> simpa only [execControl,prep,test,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure,
    Bool.false_eq_true,↓reduceIte] using branch

 theorem control_seq_exit (first : execControl atom locals ro lens env l = .ok (env',flow))
    (early : flow ≠ .normal) : execControl atom locals ro lens env (.seq l r) = .ok (env',flow) := by
  cases flow <;> simp_all [execControl,first,Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem control_load (index : Symbolic.eval env lens idx = .ok vi) (asNat : vi.asNat = .ok i)
    (fetched : fetch buf i field = .ok v)
    (declared : locals.find? (·.name == dst) = some decl)
    (unprotected : dst ∉ ro) (typed : decl.ty.accepts v = true) :
    execControl (controlReadAtom locals ro lens fetch) locals ro lens env (.load dst buf idx field check) =
      .ok ((dst,v)::env,.normal) := by
  simp only [execControl,controlReadAtom,index,asNat,fetched,declared,Option.toExcept,
    unprotected,typed,↓reduceIte,Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem binary_expr (hx : Symbolic.eval env lens x = .ok vx) (hy : Symbolic.eval env lens y = .ok vy)
    (h : evalBinary op sign vx vy = .ok v) : Symbolic.eval env lens (.binary op sign x y) = .ok v := by
  simp only [Symbolic.eval,hx,hy,h,Bind.bind,Except.bind]

 theorem safe_expr (hx : Symbolic.eval env lens x = .ok vx) (hy : Symbolic.eval env lens y = .ok vy)
    (h : safeResult op sign vx vy lo hi = .ok b) : Symbolic.eval env lens (.safe op sign x y lo hi) = .ok (.bool b) := by
  simp only [Symbolic.eval,hx,hy,h,Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem and_expr (hx : Symbolic.eval env lens x = .ok (.bool a))
    (hy : Symbolic.eval env lens y = .ok (.bool b)) :
    Symbolic.eval env lens (.andThen x y) = .ok (.bool (a && b)) := by
  cases a <;> simp only [Symbolic.eval,hx,hy,Value.asBool,Bind.bind,Except.bind,
    Bool.false_eq_true,↓reduceIte,Pure.pure,Except.pure,Bool.false_and,Bool.true_and]

 theorem not_expr (hx : Symbolic.eval env lens x = .ok (.bool a)) :
    Symbolic.eval env lens (.boolNot x) = .ok (.bool (!a)) := by
  simp only [Symbolic.eval,hx,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem add_eval (x y : Nat) : evalBinary .add .unsigned (u64 x) (u64 y) = .ok (u64 (x+y)) := by
  unfold u64
  rw [unsigned_add .w64]
  exact congrArg (fun b => Except.ok (Value.bits .w64 b)) (BitVec.ofNat_add x y).symm

 theorem size_eq (x y : Nat) (hx : x < 2^64) (hy : y < 2^64) :
    evalBinary .eq .unsigned (u64 x) (u64 y) = .ok (.bool (decide (x=y))) := by
  simp [u64,Width.bits,unsigned_eq .w64,bits_beq,BitVec.toNat_ofNat,Nat.mod_eq_of_lt hx,Nat.mod_eq_of_lt hy]

 theorem size_lt (x y : Nat) (hx : x < 2^64) (hy : y < 2^64) :
    evalBinary .lt .unsigned (u64 x) (u64 y) = .ok (.bool (decide (x<y))) := by
  simp [u64,Width.bits,unsigned_lt .w64,BitVec.toNat_ofNat,Nat.mod_eq_of_lt hx,Nat.mod_eq_of_lt hy]

end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
