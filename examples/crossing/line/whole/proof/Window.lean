-- @ref LLP 0049.019.004#one-proof-for-generated-blocks
import ArmBlock
import Prefix
namespace Line.Search
open ArmBlock
set_option maxHeartbeats 2000000
set_option maxRecDepth 8192

-- hi exclusive. Same midpoint, load and updates as the portable K loop.
-- Recursion uses the decreasing length instead of a fuel cutoff.
def binary (e : Series) (x lo : Nat) (len : Nat) : Nat :=
  if len = 0 then lo else
    let mid := lo + len/2
    if e (mid+1) ≤ x then binary e x (mid+1) (len-(len/2+1))
    else binary e x lo (len/2)
termination_by len
decreasing_by all_goals omega

theorem reference {a e n} (v : Valid a e n) (x lo len : Nat) (ok : lo+len ≤ n) :
    binary e x lo len = lo + rank e x lo len := by
  induction len using Nat.strongRecOn generalizing lo with
  | ind len ih =>
    rw [binary]
    by_cases h : len = 0
    · simp [h, rank]
    rw [ite_eq_right h]
    let m := len/2
    have part := narrow v x lo (m+1) (len-(m+1)) (by unfold m; omega)
    rw [show m+1+(len-(m+1)) = len by unfold m; omega, ← Nat.add_assoc lo m 1] at part
    rw [part]
    by_cases good : e (lo+m+1) ≤ x
    · rw [ite_eq_left good, ite_eq_left good, ih _ (by omega) _ (by omega)]
      simp only [m, Nat.add_assoc]
    · rw [ite_eq_right good, ite_eq_right good, ih _ (by omega) _ (by omega), rank, ite_eq_right good]
      rfl

structure Input where
  env : Env
  base : Nat
  cap : Nat
  n : Nat
  x : Nat
  a : Series
  e : Series
  cap32 : cap < 4294967296
  used32 : n < 4294967296
  pos32 : x < 4294967296
  origin : env.origin + 540 ≤ 18446744073709551616
  aligned : env.origin % 4 = 0 ∧ base % 4 = 0 ∧ env.output % 4 = 0
  extent : base + 4*cap < 18446744073709551616
  slot : env.output + 4 ≤ 18446744073709551616
  apart : env.output + 4 ≤ base ∨ base + 4*cap ≤ env.output

def Input.ok (i : Input) := i.cap ≤ 1048576 ∧ i.n ≤ i.cap
instance (i : Input) : Decidable i.ok := by unfold Input.ok; infer_instance

-- No premise on initialization or ordering on the rejected path.
structure Ready (i : Input) : Prop where
  ok : i.ok
  sorted : Valid i.a i.e i.n
  fits : i.e i.n < 4294967296
  init : ∀ j, j < i.n → i.env.read (i.base + 4*j) = some (i.e (j+1))

def Input.spec (i : Input) :=
  if i.ok then binary i.e i.x 0 i.n else 4294967295
def Input.totalRank (i : Input) := rank i.e i.x 0 i.n
def Input.ptr (i : Input) (o : Nat) := i.base + 4*o
def Input.splat (i : Input) : Vec := ⟨i.x,i.x,i.x,i.x⟩
def Input.bias (i : Input) := X (i.base+18446744073709551616-32)

variable {i : Input} {s : State} {o h pc : Nat} {ws : Words}

theorem Ready.size (v : Ready i) : i.n ≤ 1048576 := Nat.le_trans v.ok.2 v.ok.1
theorem Ready.addr (v : Ready i) (b : o ≤ i.n) : X (i.ptr o) = i.ptr o := by
  have := i.extent
  have := v.ok.2
  apply Nat.mod_eq_of_lt
  unfold Input.ptr
  omega

theorem Ready.read (v : Ready i) (free : s.result = none) (j : Nat) (b : j < i.n) :
    i.env.load s (i.ptr j) = some (i.e (j+1)) := by
  have fit := Nat.lt_of_le_of_lt (ordered v.sorted (show j+1 ≤ i.n from b) (Nat.le_refl _)) v.fits
  have a := i.aligned.2.1
  have l := i.extent
  have c := v.ok.2
  have b1 : i.ptr j % 4 = 0 := by unfold Input.ptr; omega
  have b2 : i.ptr j < 2^64 := by unfold Input.ptr; omega
  simp [Env.load, free, b1, b2, show i.env.read (i.ptr j) = _ from v.init j b, W,
    Nat.mod_eq_of_lt fit, guard]

theorem ls (a b : Nat) : (compare32 a b).test .ls = decide (a ≤ b) := by
  apply Bool.eq_iff_iff.mpr; simp [Flags.test,compare32]; omega

theorem hi (a b : Nat) : (compare32 a b).test .hi = decide (b < a) := by
  apply Bool.eq_iff_iff.mpr; simp [Flags.test,compare32]; omega

theorem low (a b : Nat) : (compare32 a b).test .lo = decide (a < b) := by
  apply Bool.eq_iff_iff.mpr; simp [Flags.test,compare32]

theorem Ready.word (v : Ready i) (b : o ≤ i.n) : W (i.e o) = i.e o := by
  apply Nat.mod_eq_of_lt
  exact Nat.lt_of_le_of_lt (ordered v.sorted b (Nat.le_refl _)) v.fits

-- Intentional projection. Neither predecessor's CLZ nor its scratch
-- registers are promised at an internal join.
structure Live (i : Input) (s : State) (o : Nat) : Prop where
  line : s.r 0 = i.ptr o
  pos : W (s.r 3) = i.x
  out : s.r 4 = i.env.output
  bias : s.r 5 = i.bias
  vector : s.v 0 = i.splat
  free : s.result = none

def Window (i : Input) (s : State) (len : Nat) :=
  ∃ o, o+len ≤ i.n ∧ i.totalRank = o + rank i.e i.x o len ∧ Live i s o

inductive Order where
  | far | near | early

def stepCode (k : Order) (h : Nat) : List Action :=
  let add := Action.add true 7 0 (.imm (4*h))
  let load := Action.load 8 0 (.plus (4*h-4))
  let pair := match k with
    | .far => [add, .load 8 7 (.minus 4)]
    | .near => [add, load]
    | .early => [load, add]
  pair ++ [.cmp 8 (.lsl 3 0), .select true 0 7 0 .ls]

def accept (ws : Words) (pc h : Nat) :=
  matchesAt ws pc (stepCode .far h) || matchesAt ws pc (stepCode .near h)
    || matchesAt ws pc (stepCode .early h)

@[simp] theorem setReg (s : State) (d k r : Nat) :
    (s.set d k).r r = if r = d then k else s.r r := rfl
@[simp] theorem flagReg (s : State) (f : Flags) (r : Nat) : (s.flags f).r r = s.r r := rfl
@[simp] theorem flagSet (s : State) (f : Flags) : (s.flags f).f = f := rfl

theorem execute (v : Ready i) (l : Live i s o) (pos : 0 < h)
    (space : o+(h+h) ≤ i.n) (k : Order) (pc : Nat) :
    ∃ t, segment i.env pc s (stepCode k h) = some t ∧
      Live i t (if i.e (o+h) ≤ i.x then o+h else o) := by
  have nextPtr : X (s.r 0 + 4*h) = i.ptr (o+h) := by
    rw [l.line, show i.ptr o + 4*h = i.ptr (o+h) by unfold Input.ptr; omega,
        v.addr (by omega)]
  have far : X (i.ptr (o+h) + 18446744073709551612) = i.ptr (o+h-1) := by
    have := v.addr (o:=o+h-1) (by omega)
    unfold X Input.ptr at this ⊢
    omega
  have near : X (s.r 0 + (4*h-4)) = i.ptr (o+h-1) := by
    rw [l.line, show i.ptr o + (4*h-4) = i.ptr (o+h-1) by unfold Input.ptr; omega,
        v.addr (by omega)]
  have read (u : State) (free : u.result = none) :
      i.env.load u (i.ptr (o+h-1)) = some (i.e (o+h)) := by
    rw [v.read free _ (by omega), Nat.sub_add_cancel (by omega)]
  have val := v.word (o:=o+h) (by omega)
  have cur := v.addr (o:=o) (by omega)
  have nxt := v.addr (o:=o+h) (by omega)
  have r1 := read s l.free
  have r2 := read (s.set 7 (i.ptr (o+h))) l.free
  cases k <;>
    simp only [stepCode, List.cons_append, List.nil_append, segment, exec, Option.bind_eq_bind,
      Option.bind_some, Addr.get, Operand.get, clip, ↓reduceIte, nextPtr, near] <;>
    simp [State.low, far, near, nextPtr, r1, r2, val, ls, l.pos] <;>
    refine ⟨?_, l.pos, l.out, l.bias, l.vector, l.free⟩ <;>
    split <;> simp [l.line, cur, nxt]

theorem halve (v : Ready i) (w : Window i s (h+h)) (pos : 0 < h)
    (code : accept ws pc h = true) :
    ∃ t, Runs ws i.env pc s (pc+4) t ∧ Window i t h := by
  have found : ∃ k, matchesAt ws pc (stepCode k h) = true := by
    simp only [accept, Bool.or_eq_true] at code
    rcases code with (c | c) | c
    · exact ⟨.far,c⟩
    · exact ⟨.near,c⟩
    · exact ⟨.early,c⟩
  obtain ⟨k, decoded⟩ := found
  obtain ⟨o, b, r, l⟩ := w
  obtain ⟨t, run, live⟩ := execute v l pos b k pc
  have len : (stepCode k h).length = 4 := by cases k <;> rfl
  have steps := compose decoded run
  rw [len] at steps
  refine ⟨t, steps, _, ?_, ?_, live⟩
  · split <;> omega
  · rw [r, narrow v.sorted _ _ _ _ b]
    split <;> omega

def sites (ws : Words) :=
  (List.range 17).all fun j => accept ws (82-4*j) (2^(j+3))

-- All incoming powers from 2^3 through 2^20 use this one continuation.
theorem cascade (v : Ready i) (code : sites ws = true) (j : Nat) (bound : j ≤ 17)
    (w : Window i s (2^(j+3))) :
    ∃ t, Runs ws i.env (86-4*j) s 86 t ∧ Window i t 8 := by
  induction j generalizing s with
  | zero => exact ⟨_, .same, w⟩
  | succ j ih =>
    have decoded := List.all_eq_true.mp code j (List.mem_range.mpr bound)
    rw [show j+1+3 = j+3+1 by omega, Nat.pow_succ, Nat.mul_two] at w
    obtain ⟨u, first, win⟩ := halve v w (Nat.two_pow_pos _) decoded
    obtain ⟨t, rest, tail⟩ := ih (by omega) win
    rw [show 82-4*j+4 = 86-4*j by omega] at first
    rw [show 86-4*(j+1) = 82-4*j by omega]
    exact ⟨_, first.thenRun rest, tail⟩

-- Independently encoded 6 → 3. No factor-of-two restriction on the
-- half size, no assumptions on PC alignment beyond word addressing.
example (v : Ready i) (w : Window i s 6) :
    ∃ t, Runs [0xb9400808,0x91003007,0x6b03011f,0x9a8090e0] i.env 0 s 4 t ∧
      Window i t 3 := halve (h:=3) v w (by decide) (by decide +kernel)

end Line.Search
