-- @ref LLP 0049.019.004#one-proof-for-generated-blocks
import Shape
namespace Line.Search
open ArmBlock
set_option maxHeartbeats 2000000
set_option maxRecDepth 8192

variable {i : Input} {s : State} {ws : Words}

theorem validate (c : Layout ws) (a : Args i s) :
    ∃ t, Runs ws i.env 0 s (if i.ok then 3 else 97) t ∧ Args i t := by
  let f := if i.cap ≤ 1048576 then compare32 i.n i.cap else Flags.mk false true
  have h : segment i.env 0 s guards =
      some ((s.flags (compare32 i.cap 1048576)).flags f) := by
    simp [guards, segment, exec, Operand.get, State.low, a.cap, a.used, ls, f,
      show W 1048576 = 1048576 by decide]
  refine ⟨(s.flags (compare32 i.cap 1048576)).flags f, (compose c.check h).thenRun (.step c.bad ?_ .same),
    a.line,a.cap,a.used,a.pos,a.out,a.free⟩
  change next i.env 2 _ _ = _
  by_cases b : i.cap ≤ 1048576
  · simp [next, f, b, hi, Input.ok, ← Nat.not_le, ite_not]
  · simp [next, f, b, Input.ok, Flags.test]

theorem classify (c : Layout ws) (a : Args i s) :
    ∃ t, Runs ws i.env 3 s (if i.n < 8 then 99 else 6) t ∧ Args i t ∧
      t.r 6 = leading i.n := by
  have h : segment i.env 3 s count =
      some ((s.set 6 (leading i.n)).flags (compare32 i.n 8)) := by
    simp [count, segment, exec, Operand.get, State.low, a.used, show W 8 = 8 by decide]
  refine ⟨(s.set 6 (leading i.n)).flags (compare32 i.n 8), (compose c.clz h).thenRun (.step c.short ?_ .same),
    ⟨a.line,a.cap,a.used,a.pos,a.out,a.free⟩,rfl⟩
  simp [next, low, count]

theorem powers (v : Ready i) (large : 8 ≤ i.n) :
    3 ≤ i.n.log2 ∧ i.n.log2 ≤ 20 ∧
    2^i.n.log2 ≤ i.n ∧ i.n-2^i.n.log2 < 2^i.n.log2 := by
  have nz : i.n ≠ 0 := by omega
  have left := Nat.log2_self_le nz
  have right := Nat.lt_log2_self (n:=i.n)
  rw [Nat.pow_succ] at right
  have max := v.size
  have lim : ¬ 21 ≤ i.n.log2 := by rw [Nat.le_log2 nz]; omega
  exact ⟨(Nat.le_log2 nz).mpr large, by omega, left, by omega⟩

theorem locateWindow (c : Layout ws) (a : Args i s) (v : Ready i) (large : 8 ≤ i.n)
    (lead : s.r 6 = leading i.n) :
    ∃ t, Runs ws i.env 6 s 9 t ∧ Args i t ∧ t.r 6 = 31-i.n.log2 ∧
      t.r 7 = i.n-2^i.n.log2 := by
  obtain ⟨lo, up, fits, _⟩ := powers v large
  have cl : s.r 6 = 31-i.n.log2 := by simp [lead, leading, show i.n ≠ 0 by omega]
  have k : W (s.r 6) % 32 = 31-i.n.log2 := by rw [cl]; unfold W; omega
  have shift : 2147483648 / 2^(31-i.n.log2) = 2^i.n.log2 := by
    have p : 2147483648 = 2^(31-i.n.log2) * 2^i.n.log2 := by
      rw [← Nat.pow_add, Nat.sub_add_cancel (by omega)]
    rw [p, Nat.mul_div_cancel_left _ (Nat.two_pow_pos _)]
  have sub : W (s.r 2 + 18446744073709551616 - X (2^i.n.log2)) = i.n-2^i.n.log2 := by
    have := a.used
    have := v.size
    unfold W X at *
    omega
  have h : segment i.env 6 s locate =
      some (((s.set 7 2147483648).set 7 (2^i.n.log2)).set 7 (i.n-2^i.n.log2)) := by
    simp [locate, segment, exec, State.low, Operand.get, clip, k, shift, sub,
      show W 2147483648 = 2147483648 by decide]
  exact ⟨_, compose c.start h, ⟨a.line,a.cap,a.used,a.pos,a.out,a.free⟩,cl,rfl⟩

-- ADR may wrap even though the final destination does not. Reconstruct
-- the byte address at any origin before converting to a word PC.
def target (i : Input) := 86 - 4*(i.n.log2-3)

theorem address (v : Ready i) (large : 8 ≤ i.n) :
    X (X (i.env.origin + 18446744073709551512) + (31-i.n.log2)*16) =
      i.env.origin + 4*target i := by
  obtain ⟨lo, up, _, _⟩ := powers v large
  have := i.origin
  unfold X target
  rw [Nat.mod_add_mod]
  omega

theorem jump
    (dest : s.r 10 = i.env.origin + 4*target i) :
    next i.env 17 s (.indirect 10) = some (target i,s) := by
  have small : target i ≤ 86 := Nat.sub_le _ _
  have off : X (s.r 10 + 18446744073709551616 - i.env.origin) = 4*target i := by
    rw [dest]; unfold X; omega
  simp [next, off, guard]

def computed (i : Input) :=
  X (i.env.origin + 4*11 + 18446744073709551616 - 148)

theorem adjust (v : Ready i) (large : 8 ≤ i.n) :
    X (computed i + (31-i.n.log2)*16) = i.env.origin + 4*target i := by
  unfold computed
  rw [show i.env.origin + 4*11 + 18446744073709551616 - 148 =
        i.env.origin + 18446744073709551512 by omega]
  exact address v large

theorem enter (a : Args i s) (v : Ready i) (large : 8 ≤ i.n)
    (lead : s.r 6 = 31-i.n.log2) (d : Nat) (offset : s.r 7 = d) (ok : d < i.n) :
    ∃ t, segment i.env 9 s probe = some t ∧
      t.r 10 = i.env.origin + 4*target i ∧ Live i t (if i.e (d+1) ≤ i.x then d else 0) := by
  have ptr : X (i.base + d*4) = i.ptr d := by rw [Nat.mul_comm]; exact v.addr (by omega)
  have load := v.read a.free d ok
  have value := v.word (o:=d+1) ok
  have base : X i.base = i.base := v.addr (o:=0) (by omega)
  have addr := adjust v large
  have index : (Addr.index 7 2).get s (s.r 0) = i.ptr d := by
    rw [Addr.get,a.line,offset]; exact ptr
  have r : ∀ u : State, (Addr.minus 148).get u (i.env.origin+4*11) = computed i := fun _ => rfl
  simp only [probe, segment, exec, Option.bind_eq_bind, Option.bind_some, index, load,
    Option.pure_def, r, show 9+1+1 = 11 by decide]
  simp [State.low, Operand.get, clip, lead, a.pos, value, ls, ptr, a.line, offset]
  refine ⟨?_, ?_, a.pos, a.out, ?_, rfl, a.free⟩
  · exact addr
  · split <;> simp [v.addr (o:=d) (by omega), base, show i.ptr 0 = i.base by rfl]
  · simp [Input.bias, show X 32 = 32 by decide]

theorem descend (c : Layout ws) (a : Args i s) (v : Ready i) (large : 8 ≤ i.n)
    (lead : s.r 6 = leading i.n) :
    ∃ t, Runs ws i.env 6 s 86 t ∧ Window i t 8 := by
  obtain ⟨lo, up, fits, rem⟩ := powers v large
  let d := i.n-2^i.n.log2
  obtain ⟨u, init, args, cl, off⟩ := locateWindow c a v large lead
  obtain ⟨t, step, dest, live⟩ := enter args v large cl d off (by unfold d; omega)
  have w : Window i t (2^(i.n.log2-3+3)) := by
    rw [Nat.sub_add_cancel lo]
    refine ⟨_, ?_, ?_, live⟩
    · unfold d; split <;> omega
    · unfold Input.totalRank
      rw [overlap v.sorted i.x d (2^i.n.log2) (by unfold d; omega) rem]
      split <;> simp
  obtain ⟨_, rest, out⟩ := cascade v c.blocks _ (by omega) w
  exact ⟨_, init.thenRun ((compose c.pick step).thenRun (.step c.dispatch (jump dest) rest)), out⟩
end Line.Search
