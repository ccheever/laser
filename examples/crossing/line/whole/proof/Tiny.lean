-- @ref LLP 0049.019.004#one-proof-for-generated-blocks
import Shape
namespace Line.Search
open ArmBlock
set_option maxHeartbeats 2000000
set_option maxRecDepth 8192

variable {i : Input} {s : State} {ws : Words}

def partialRank (i : Input) (m : Nat) := rank i.e i.x 0 m

theorem smallRank (i : Input) (m : Nat) (h : m ≤ 3) :
    W (partialRank i m) = partialRank i m := by
  have := rankBound i.e i.x 0 m
  unfold partialRank W
  omega

theorem inc (i : Input) (m : Nat) (h : m ≤ 2) :
    (if i.x < i.e (m+1) then partialRank i m else W (partialRank i m+1)) =
      partialRank i (m+1) := by
  have := rankBound i.e i.x 0 m
  unfold partialRank W
  rw [rank, Nat.zero_add]
  split <;> split <;> omega

theorem start (i : Input) :
    (if i.x < i.e 1 then 0 else W 1) = partialRank i 1 := inc i 0 (by decide)

theorem readBase (v : Ready i) (a : Args i s) (j : Nat) (b : j < i.n) :
    i.env.load s (X (s.r 0 + 4*j)) = some (i.e (j+1)) := by
  rw [a.line, show i.base + 4*j = i.ptr j by rfl, v.addr (by omega)]
  exact v.read a.free j b

theorem one (c : Layout ws) (v : Ready i) (a : Args i s) (n : i.n = 1)
    (value : s.r 5 = i.e 1) : ∃ t, Runs ws i.env 132 s 94 t ∧ Result i t := by
  have run : segment i.env 132 s single =
      some ((s.flags (compare32 (i.e 1) i.x)).set 2 (partialRank i 1)) := by
    simp [single, segment, exec, State.low, Operand.get, value, v.word (o:=1) (by omega),
      a.pos, hi, start]
  refine ⟨_, (compose c.last run).thenRun (.step c.done1 rfl .same), ?_, a.out, a.free⟩
  rw [v.spec]
  change W (partialRank i 1) = rank i.e i.x 0 i.n
  rw [smallRank _ _ (by decide), n]
  rfl

theorem save (c : Layout ws) (v : Ready i) (a : Args i s)
    (value : s.r 5 = partialRank i i.n) (n : i.n < 4) :
    ∃ t, Runs ws i.env 130 s 94 t ∧ Result i t := by
  have run : segment i.env 130 s [.copy 2 5] = some (s.set 2 (partialRank i i.n)) := by
    simp [segment, exec, State.low, value, smallRank i i.n (by omega)]
  refine ⟨_, (compose c.copy run).thenRun (.step c.done2 rfl .same), ?_, a.out, a.free⟩
  rw [v.spec]
  exact smallRank _ _ (by omega)

theorem three (c : Layout ws) (v : Ready i) (a : Args i s) (n : i.n = 3)
    (value : s.r 5 = partialRank i 2) :
    ∃ t, Runs ws i.env 127 s 94 t ∧ Result i t := by
  have load : i.env.load s (X (s.r 0+8)) = some (i.e 3) := readBase v a 2 (by omega)
  let t := ((s.set 6 (i.e 3)).flags (compare32 (i.e 3) i.x)).set 5 (partialRank i 3)
  have run : segment i.env 127 s third = some t := by
    simp [third, segment, exec, Addr.get, State.low, Operand.get, load,
      v.word (o:=3) (by omega), a.pos, value, hi, smallRank i 2 (by decide), t,
      show (if i.x < i.e 3 then partialRank i 2 else W (partialRank i 2+1)) =
        partialRank i 3 from inc i 2 (by decide)]
  have args : Args i t := ⟨a.line,a.cap,a.used,a.pos,a.out,a.free⟩
  obtain ⟨u,r,out⟩ := save c v args (by rw [n]; rfl) (by omega)
  exact ⟨_, (compose c.three run).thenRun r, out⟩

theorem two (c : Layout ws) (v : Ready i) (a : Args i s) (lo : 2 ≤ i.n) (n : i.n < 4)
    (value : s.r 5 = i.e 1) :
    ∃ t, Runs ws i.env 120 s 94 t ∧ Result i t := by
  have load : i.env.load s (X (s.r 0+4)) = some (i.e 2) := readBase v a 1 lo
  let t := (((((s.set 6 (i.e 2)).flags (compare32 (i.e 1) i.x)).set 5
    (partialRank i 1)).flags (compare32 (i.e 2) i.x)).set 5
    (partialRank i 2)).flags (compare32 i.n 3)
  have run : segment i.env 120 s second = some t := by
    simp [second, segment, exec, Addr.get, State.low, Operand.get, load, value,
      v.word (o:=1) (by omega), v.word (o:=2) lo, a.pos, a.used, hi, start, t,
      smallRank i 1 (by decide), show W 3 = 3 by decide,
      show (if i.x < i.e 2 then partialRank i 1 else W (partialRank i 1+1)) =
        partialRank i 2 from inc i 1 (by decide)]
  have args : Args i t := ⟨a.line,a.cap,a.used,a.pos,a.out,a.free⟩
  have f : t.f = compare32 i.n 3 := rfl
  by_cases b : i.n < 3
  · obtain ⟨_,r,out⟩ := save c v args (by rw [show i.n = 2 by omega]; rfl) n
    exact ⟨_, (compose c.two run).thenRun (.step c.both (by simp [next,f,low,b]) r), out⟩
  · obtain ⟨_,r,out⟩ := three c v args (by omega) rfl
    exact ⟨_, (compose c.two run).thenRun (.step c.both (by simp [next,f,low,b,second]) r), out⟩

theorem tiny (c : Layout ws) (v : Ready i) (a : Args i s) (n : i.n < 4) :
    ∃ t, Runs ws i.env 116 s 94 t ∧ Result i t := by
  by_cases z : i.n = 0
  · refine ⟨s, .step c.empty (by simp [next,State.low,a.used,z]) .same, ?_, a.out, a.free⟩
    simp [a.used,v.spec,Input.totalRank,z,rank]
  have load : i.env.load s (X (s.r 0)) = some (i.e 1) := readBase v a 0 (by omega)
  let t := (s.set 5 (i.e 1)).flags (compare32 i.n 2)
  have run : segment i.env 117 s first = some t := by
    simp [first,segment,exec,State.low,Operand.get,Addr.get,load,a.used,t,show W 2 = 2 by decide]
  have args : Args i t := ⟨a.line,a.cap,a.used,a.pos,a.out,a.free⟩
  have f : t.f = compare32 i.n 2 := rfl
  have startRun : Runs ws i.env 116 s 119 t :=
    .step c.empty (by simp [next,State.low,a.used,z]) (compose c.one run)
  by_cases b : i.n < 2
  · obtain ⟨_,r,out⟩ := one c v args (by omega) rfl
    exact ⟨_, startRun.thenRun (.step c.only (by simp [next,f,low,b]) r), out⟩
  · obtain ⟨_,r,out⟩ := two c v args (by omega) n rfl
    exact ⟨_, startRun.thenRun (.step c.only (by simp [next,f,low,b]) r), out⟩
end Line.Search
