import S6.SurfaceContext

-- @ref LLP 0002.003.001#8-the-s6-pilot — folded construct equations keep prepared reads available to rewriting.
namespace S6.Surface
open Validator.Showcase.FragmentV1
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

theorem nat_value (k : IntTy) (n : Nat) (hn : n < 2^k.width.bits) :
    (Val.nat k n).asNat = .ok n := by
  simp only [Val.nat,Val.asNat,Value.asNat,IntTy.width,BitVec.toNat_ofNat,Pure.pure,Except.pure]
  cases k <;> simpa only [IntTy.width,Width.bits] using congrArg Except.ok (Nat.mod_eq_of_lt hn)

theorem eval_var : eval ls p (fuel+1) c (.var name) = c.read name := rfl
theorem eval_num (hn : n ≤ k.max) :
    eval ls p (fuel+1) c (.num k n) = .ok (Val.nat k n) := by
  simp only [eval,hn,↓reduceIte,Pure.pure,Except.pure]

theorem eval_binary (op : Op) (h1 : op ≠ .andThen) (h2 : op ≠ .orElse)
    (left : eval ls p fuel c lhs = .ok x) (right : eval ls p fuel c rhs = .ok y) :
    eval ls p (fuel+1) c (.binary op lhs rhs) = checkedBinary op x y := by
  cases op <;> simp only [eval,left,right,Bind.bind,Except.bind] <;> contradiction

theorem checked_nat (k : IntTy) [Unsigned k] (x y : Nat) (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) :
    checkedBinary op (Val.nat k x) (Val.nat k y) =
      match op with
      | .eq => .ok (.bool (x == y))
      | .ne => .ok (.bool (x != y))
      | .lt => .ok (.bool (x < y))
      | .le => .ok (.bool (x ≤ y))
      | .ge => .ok (.bool (x ≥ y))
      | .add => if x+y ≤ k.max then .ok (Val.nat k (x+y)) else .error (.trap "E_OVERFLOW")
      | .sub => if y ≤ x then .ok (Val.nat k (x-y)) else .error (.trap "E_OVERFLOW")
      | _ => checkedBinary op (Val.nat k x) (Val.nat k y) := by
  have same : (k != k) = false := by cases k <;> rfl
  cases op <;> first | rfl | (simp [checkedBinary,Val.nat,Value.asNat,
    lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure,same,Unsigned.nonsigned (k := k),
    BitVec.toNat_ofNat,Nat.mod_eq_of_lt hx,Nat.mod_eq_of_lt hy] <;> rfl)

theorem eval_nat_binary [Unsigned k] (op : Op) (h1 : op ≠ .andThen) (h2 : op ≠ .orElse)
    (left : eval ls p fuel c lhs = .ok (Val.nat k x))
    (right : eval ls p fuel c rhs = .ok (Val.nat k y))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) :
    eval ls p (fuel+1) c (.binary op lhs rhs) =
      match op with
      | .eq => .ok (.bool (x == y))
      | .ne => .ok (.bool (x != y))
      | .lt => .ok (.bool (x < y))
      | .le => .ok (.bool (x ≤ y))
      | .ge => .ok (.bool (x ≥ y))
      | .add => if x+y ≤ k.max then .ok (Val.nat k (x+y)) else .error (.trap "E_OVERFLOW")
      | .sub => if y ≤ x then .ok (Val.nat k (x-y)) else .error (.trap "E_OVERFLOW")
      | _ => checkedBinary op (Val.nat k x) (Val.nat k y) := by
  rw [eval_binary op h1 h2 left right]
  cases op <;> exact checked_nat k x y hx hy

theorem read_heap (c : Context) (heap : State) (name : String) : ({c with heap := heap} : Context).read name = c.read name := rfl
theorem buffer_heap (c : Context) (heap : State) (name : String) : ({c with heap := heap} : Context).buffer name = c.buffer name := rfl

theorem read_reserve_scalar (c : Context) (name : String) (reservations : List (String × Bool))
    (read : c.read name = .ok (.scalar kind value)) :
    ({c with reservations := reservations} : Context).read name = .ok (.scalar kind value) := by
  unfold Context.read at read ⊢
  cases found : c.locals.find? (·.1 == name) with
  | none =>
    cases bf : c.buffers.find? (·.name == name) <;>
      simp [found,bf,lift,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Except.mapError] at read
    split at read <;> cases read
  | some pair =>
    rcases pair with ⟨n,v⟩
    cases v <;> simp only [found,Bind.bind,Except.bind,Pure.pure,Except.pure] at read ⊢
    all_goals first | exact read | (split at read <;> cases read)

theorem buffer_read {c : Context} (buf : c.buffer name = .ok b) : c.read name = .ok (.buffer b) := by
  unfold Context.buffer at buf
  cases h : c.read name with
  | error e => simp only [h,Bind.bind,Except.bind] at buf; cases buf
  | ok v => cases v <;> simp only [h,Bind.bind,Except.bind,Pure.pure,Except.pure] at buf <;> cases buf; rfl

theorem exec_add_local [Unsigned k] (read : c.read name = .ok (Val.nat k x))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) (literal : y ≤ k.max) (bound : x+y ≤ k.max)
    (rest : ErasedExec ls p ss (c.set name (Val.nat k (x+y))) flow final) :
    ErasedExec ls p (.addAssign (.local name) (.num k y) :: ss) c flow final := by
  apply ErasedExec.addAssign (fuel := 1) (dst := .local name) (x := Val.nat k x) (y := Val.nat k y) (v := Val.nat k (x+y))
    rfl read (eval_num literal) _ rfl rest
  rw [checked_nat k x y hx hy]
  simp only [bound,↓reduceIte]

theorem exec_sub_local [Unsigned k] (read : c.read name = .ok (Val.nat k x))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) (literal : y ≤ k.max) (bound : y ≤ x)
    (rest : ErasedExec ls p ss (c.set name (Val.nat k (x-y))) flow final) :
    ErasedExec ls p (.subAssign (.local name) (.num k y) :: ss) c flow final := by
  apply ErasedExec.subAssign (fuel := 1) (dst := .local name) (x := Val.nat k x) (y := Val.nat k y) (v := Val.nat k (x-y))
    rfl read (eval_num literal) _ rfl rest
  rw [checked_nat k x y hx hy]
  simp only [bound,↓reduceIte]

theorem eval_nat_eq [Unsigned k] (left : eval ls p fuel c lhs = .ok (Val.nat k x))
    (right : eval ls p fuel c rhs = .ok (Val.nat k y))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) :
    eval ls p (fuel+1) c (.binary .eq lhs rhs) = .ok (.bool (x == y)) :=
  eval_nat_binary .eq (by intro h; cases h) (by intro h; cases h) left right hx hy

theorem eval_nat_ne [Unsigned k] (left : eval ls p fuel c lhs = .ok (Val.nat k x))
    (right : eval ls p fuel c rhs = .ok (Val.nat k y))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) :
    eval ls p (fuel+1) c (.binary .ne lhs rhs) = .ok (.bool (x != y)) :=
  eval_nat_binary .ne (by intro h; cases h) (by intro h; cases h) left right hx hy

theorem eval_nat_lt [Unsigned k] (left : eval ls p fuel c lhs = .ok (Val.nat k x))
    (right : eval ls p fuel c rhs = .ok (Val.nat k y))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) :
    eval ls p (fuel+1) c (.binary .lt lhs rhs) = .ok (.bool (x < y)) :=
  eval_nat_binary .lt (by intro h; cases h) (by intro h; cases h) left right hx hy

theorem eval_nat_ge [Unsigned k] (left : eval ls p fuel c lhs = .ok (Val.nat k x))
    (right : eval ls p fuel c rhs = .ok (Val.nat k y))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) :
    eval ls p (fuel+1) c (.binary .ge lhs rhs) = .ok (.bool (x ≥ y)) :=
  eval_nat_binary .ge (by intro h; cases h) (by intro h; cases h) left right hx hy

theorem eval_nat_add [Unsigned k] (left : eval ls p fuel c lhs = .ok (Val.nat k x))
    (right : eval ls p fuel c rhs = .ok (Val.nat k y))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) (bound : x+y ≤ k.max) :
    eval ls p (fuel+1) c (.binary .add lhs rhs) = .ok (Val.nat k (x+y)) := by
  rw [eval_nat_binary .add (by intro h; cases h) (by intro h; cases h) left right hx hy]
  simp only [bound,↓reduceIte]

theorem eval_nat_sub [Unsigned k] (left : eval ls p fuel c lhs = .ok (Val.nat k x))
    (right : eval ls p fuel c rhs = .ok (Val.nat k y))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) (bound : y ≤ x) :
    eval ls p (fuel+1) c (.binary .sub lhs rhs) = .ok (Val.nat k (x-y)) := by
  rw [eval_nat_binary .sub (by intro h; cases h) (by intro h; cases h) left right hx hy]
  simp only [bound,↓reduceIte]

theorem eval_local_eq [Unsigned k] (read : c.read name = .ok (Val.nat k x))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) (literal : y ≤ k.max) :
    eval ls p (fuel+2) c (.binary .eq (.var name) (.num k y)) = .ok (.bool (x == y)) :=
  eval_nat_eq read (eval_num literal) hx hy

theorem eval_local_eq_false [Unsigned k] (read : c.read name = .ok (Val.nat k x))
    (hx : x < 2^k.width.bits) (hy : y < 2^k.width.bits) (literal : y ≤ k.max) (different : x ≠ y) :
    eval ls p (fuel+2) c (.binary .eq (.var name) (.num k y)) = .ok (.bool false) := by
  rw [eval_local_eq read hx hy literal,beq_eq_false_iff_ne.mpr different]

end S6.Surface
