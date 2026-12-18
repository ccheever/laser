-- @ref LLP 0049.019.004#one-proof-for-generated-blocks
import Shape
namespace Line.Search
open ArmBlock
set_option maxHeartbeats 2000000
set_option maxRecDepth 8192

variable {i : Input} {s : State} {o : Nat} {ws : Words}

def lanes (i : Input) (o : Nat) : Vec :=
  ⟨i.e (o+1), i.e (o+2), i.e (o+3), i.e (o+4)⟩

theorem four (v : Ready i) (free : s.result = none) (b : o+4 ≤ i.n) :
    i.env.quad s (i.ptr o) = some (lanes i o) := by
  simp [Env.quad, lanes,
    show i.ptr o + 4 = i.ptr (o+1) by unfold Input.ptr; omega,
    show i.ptr o + 8 = i.ptr (o+2) by unfold Input.ptr; omega,
    show i.ptr o + 12 = i.ptr (o+3) by unfold Input.ptr; omega,
    v.read free o (by omega), v.read free (o+1) (by omega),
    v.read free (o+2) (by omega), v.read free (o+3) (by omega)]

def maskGT (i : Input) (o : Nat) := (lanes i o).zip (compareLane false) i.splat
def maskGE (i : Input) (o : Nat) := i.splat.zip (compareLane true) (lanes i o)
def bit (a x : Nat) := if a ≤ x then 1 else 0

theorem cnt (i : Input) (o : Nat) : rank i.e i.x o 4 =
    bit (i.e (o+1)) i.x + bit (i.e (o+2)) i.x +
    bit (i.e (o+3)) i.x + bit (i.e (o+4)) i.x := by
  simp [rank, bit]

theorem gt (a x : Nat) : W (compareLane false a x + 1) = bit a x := by
  by_cases h : a ≤ x
  · simp [compareLane, bit, h, Nat.not_lt.mpr h]; rfl
  · simp [compareLane, bit, h, Nat.lt_of_not_le h]; rfl

theorem ge (a x : Nat) : W (compareLane true x a + bit a x) = 0 := by
  by_cases h : a ≤ x
  · rcases Nat.eq_or_lt_of_le h with q|q
    · subst a; simp [compareLane, bit]; rfl
    · simp [compareLane, bit, h, q]; rfl
  · have := Nat.lt_of_not_le h
    simp [compareLane, bit, h, show ¬x > a by omega, show x ≠ a by omega]; rfl

-- @ref LLP 0049.019.005#endpoints-and-a-concrete-execution
-- FMOV to W takes the low word. ADDV already returns that width.
theorem sum32 (p : Vec) : p.sum < 4294967296 := Nat.mod_lt _ (by decide)
theorem round (p : Vec) : W p.sum = p.sum := Nat.mod_eq_of_lt (sum32 _)

theorem gtSum (i : Input) (o : Nat) :
    W ((maskGT i o).sum + 4) = rank i.e i.x o 4 := by
  rw [cnt]
  have h1 := gt (i.e (o+1)) i.x
  have h2 := gt (i.e (o+2)) i.x
  have h3 := gt (i.e (o+3)) i.x
  have h4 := gt (i.e (o+4)) i.x
  have h := rankBound i.e i.x o 4
  rw [cnt] at h
  simp only [maskGT, Vec.sum, Vec.zip, lanes, Input.splat, W] at *
  omega

theorem geSum (i : Input) (o : Nat) :
    W ((maskGE i o).sum + rank i.e i.x o 4) = 0 := by
  rw [cnt]
  have h1 := ge (i.e (o+1)) i.x
  have h2 := ge (i.e (o+2)) i.x
  have h3 := ge (i.e (o+3)) i.x
  have h4 := ge (i.e (o+4)) i.x
  simp only [maskGE, Vec.sum, Vec.zip, lanes, Input.splat, W] at *
  omega

theorem addSum (p q : Vec) :
    (p.zip (fun x y => W (x+y)) q).sum = W (p.sum + q.sum) := by
  simp only [Vec.sum, Vec.zip, W, Nat.add_mod_mod, Nat.mod_add_mod]
  omega

theorem eight (v : Ready i) (b : o+8 ≤ i.n) :
    W (((maskGT i o).zip (fun x y => W (x+y)) (maskGT i (o+4))).sum + W (4*o+32)/4) =
      o + rank i.e i.x o 8 := by
  rw [addSum, show 8 = 4+4 by decide, splitRank]
  have h1 := gtSum i o
  have h2 := gtSum i (o+4)
  have b1 := rankBound i.e i.x o 4
  have b2 := rankBound i.e i.x (o+4) 4
  have := v.size
  unfold W at *
  omega

theorem difference (v : Ready i) (b : o+8 ≤ i.n) :
    X (i.ptr o + 18446744073709551616 - X i.bias) = 4*o+32 := by
  have := i.extent
  have := v.ok.2
  unfold Input.ptr Input.bias X
  omega

theorem tail (c : Layout ws) (v : Ready i) (w : Window i s 8) :
    ∃ t, Runs ws i.env 86 s 94 t ∧ Result i t := by
  obtain ⟨o, b, eq, l⟩ := w
  have addr : X (s.r 0) = i.ptr o := by rw [l.line, v.addr (by omega)]
  have left := four v l.free (o:=o) (by omega)
  have right := four v l.free (o:=o+4) (by omega)
  have more : i.ptr o + 16 = i.ptr (o+4) := by unfold Input.ptr; omega
  have sub : X (s.r 0 + 18446744073709551616 - X (s.r 5)) = 4*o+32 := by
    rw [l.line,l.bias]; exact difference v b
  suffices ∃ t, segment i.env 86 s lastEight = some t ∧ Result i t by
    obtain ⟨t, r, out⟩ := this
    exact ⟨t, compose c.tail r, out⟩
  simp [lastEight, segment, exec, Addr.get, Operand.get, clip, addr, left, more, right,
    sub, l.vector]
  refine ⟨?_, l.out, l.free⟩
  simp only [setReg, ↓reduceIte, wordTwice]
  rw [v.spec, eq, round]
  exact eight v b

-- For 4..7 entries the last four overlap the first. A zero mask
-- sum means no hit there, since the sum contains at most four -1s.
theorem pairResult (v : Ready i) (d : Nat) (shape : d+4=i.n) (bound : d<4)
    (a b : Nat) (firstSum : W (a + rank i.e i.x 0 4) = 0)
    (lastSum : W (b + rank i.e i.x d 4) = 0)
    (lo : a < 4294967296) (hi : b < 4294967296) :
    (if b = 0 then W (4294967296-a) else W (d+18446744073709551616-b)) = i.totalRank := by
  unfold Input.totalRank
  rw [overlap v.sorted _ _ _ shape bound]
  have r := rankBound i.e i.x 0 4
  have q := rankBound i.e i.x d 4
  by_cases fits : i.e (d+1) ≤ i.x
  · have pos : 0 < rank i.e i.x d 4 := by
      rw [show 4 = 1+3 by decide, splitRank, allLeft v.sorted _ _ _ (by omega) fits]
      omega
    rw [ite_eq_left fits]
    unfold W at *
    split <;> omega
  · have miss := noRight v.sorted i.x d 4 (by omega) (by omega)
    rw [ite_eq_right fits]
    unfold W at *
    split <;> omega

theorem wide (p : Vec) : X p.sum = p.sum := by
  have := sum32 p
  exact Nat.mod_eq_of_lt (by omega)

theorem pairs (c : Layout ws) (v : Ready i) (a : Args i s) (lo : 4 ≤ i.n) (hi : i.n < 8) :
    ∃ t, Runs ws i.env 101 s 94 t ∧ Result i t := by
  let d := i.n-4
  have addr : X (s.r 0) = i.ptr 0 := by rw [a.line]; exact v.addr (o:=0) (by omega)
  have endp : X (s.r 0 + W (s.r 2)*4) = i.ptr i.n := by
    rw [a.line, a.used, Nat.mul_comm]; exact v.addr (Nat.le_refl _)
  have last : X (i.ptr i.n + 18446744073709551600) = i.ptr d := by
    have h := v.addr (o:=d) (by unfold d; omega)
    unfold Input.ptr d X at h ⊢
    omega
  have l := four v a.free (o:=0) lo
  have r := four v (s:= (s.vec 1 (lanes i 0)).set 7 (i.ptr i.n)) a.free
    (o:=d) (by unfold d; omega)
  have sub : W (s.r 2 + 18446744073709551616 - X 4) = d := by
    have := a.used
    unfold d X W at *
    omega
  have eq := pairResult v d (by unfold d; omega) (by unfold d; omega)
    _ _ (geSum i 0) (geSum i d) (sum32 _) (sum32 _)
  suffices ∃ t, segment i.env 101 s twoQuads = some t ∧ Result i t by
    obtain ⟨t, run, out⟩ := this
    exact ⟨t, (compose c.pairs run).thenRun (.step c.done4 rfl .same), out⟩
  simp [twoQuads, segment, exec, Addr.get, Operand.get, clip, State.low, addr, l, last,
    r, endp, a.pos, sub, round, wide, Flags.test, compare32, show W 0 = 0 by decide]
  refine ⟨?_, a.out, a.free⟩
  rw [v.spec, ← eq]
  simp [maskGE, Input.splat, apply_ite W]
  split <;> simp_all only [↓reduceIte]
end Line.Search
