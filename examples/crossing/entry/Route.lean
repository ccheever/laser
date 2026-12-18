-- @ref LLP 0049.017.010.003#moving-machine-control-flow
import ArmBlock
namespace ArmBlock.Route
set_option maxRecDepth 4096
set_option maxHeartbeats 1200000

-- These expressions live only between two ordinary operations. The
-- register bank is fixed until then, so one comparison describes NZCV.
abbrev Mark := Option (Nat × Operand)
def mark (s : State) : Mark → State
  | none => s
  | some (a,b) => s.flags (compare32 (s.low a) (W (b.get s false)))

inductive Atom where
  | zero (r : Nat)
  | flag (m : Mark) (c : Cond)
  deriving DecidableEq

def Atom.eval (s : State) : Atom → Bool
  | .zero r => s.low r == 0
  | .flag m c => (mark s m).f.test c

abbrev Facts := Atom → Option Bool
def Valid (s : State) (f : Facts) := ∀ k v, f k = some v → k.eval s = v
def assign (f : Facts) (k : Atom) (v : Bool) : Facts :=
  fun j => if j = k then some v else f j

theorem Valid.add {s f} (h : Valid s f) (k : Atom) :
    Valid s (assign f k (k.eval s)) := by
  intro j x hx
  unfold assign at hx
  split at hx
  · subst j; exact Option.some.inj hx
  · exact h j x hx

inductive Edge where
  | go (pc : Nat) (m : Mark)
  | test (k : Atom) (yes no : Nat)
  | stop

def edge (pc : Nat) (m : Mark) : Op → Edge
  | .act .nop => .go (pc+1) m
  | .act (.cmp a b) => .go (pc+1) (some (a,b))
  | .jump k => .go k m
  | .zero r k => .test (.zero r) k (pc+1)
  | .nonzero r k => .test (.zero r) (pc+1) k
  | .branch .eq k => .test (.flag m .eq) k (pc+1)
  | .branch .ne k => .test (.flag m .eq) (pc+1) k
  | .branch .hs k => .test (.flag m .hs) k (pc+1)
  | .branch .lo k => .test (.flag m .hs) (pc+1) k
  | .branch .hi k => .test (.flag m .hi) k (pc+1)
  | .branch .ls k => .test (.flag m .hi) (pc+1) k
  | _ => .stop

theorem go {pc m op j n} (h : edge pc m op = .go j n) (s : State) (e : Env) :
    next e pc (mark s m) op = some (j,mark s n) := by
  cases op <;> try contradiction
  case branch c _ => cases c <;> contradiction
  case jump => cases h; rfl
  case act a =>
    cases a <;> try contradiction
    · cases h; rfl
    · cases h
      cases m with
      | none => rfl
      | some x => rcases x with ⟨_,y⟩; cases y <;> rfl

theorem test {pc m op k y n} (h : edge pc m op = .test k y n) (s : State) (e : Env) :
    next e pc (mark s m) op = some ((if k.eval s then y else n),mark s m) := by
  have low (i : Nat) : (mark s m).low i = s.low i := by
    cases m with
    | none => rfl
    | some x => cases x; rfl
  cases op <;> try contradiction
  case act a => cases a <;> contradiction
  case zero | nonzero => cases h; simp [next,Atom.eval,low]
  case branch c _ =>
    cases c <;> cases h <;> simp [next,Atom.eval,Flags.test]
    all_goals
      have bit (b : Bool) : b = true ∨ b = false := by cases b <;> simp
      rcases bit (mark s m).f.c with hc | hc <;>
        rcases bit (mark s m).f.z with hz | hz <;> simp_all


-- Only pure control can precede a meeting. In particular the proof
-- cannot erase an extra read by choosing a state in which it is idle.
inductive Lead (ws : Words) : Nat → State → Nat → State → Prop where
  | same : Lead ws pc s pc s
  | step {pc s op j t p z} : fetch ws pc = some op →
      (∀ e, next e pc s op = some (j,t)) → Lead ws j t p z → Lead ws pc s p z

inductive Stop where
  | unknown
  | ask (k : Atom)
  | found (pc : Nat) (m : Mark) (op : Op)

def seek (ws : Words) (f : Facts) : Nat → Nat → Mark → Stop
  | 0, _, _ => .unknown
  | fuel+1, pc, m =>
    match fetch ws pc with
    | none => .unknown
    | some op =>
      match edge pc m op with
      | .go j n => seek ws f fuel j n
      | .test k y n =>
        match f k with
        | none => .ask k
        | some v => seek ws f fuel (if v then y else n) m
      | .stop => .found pc m op

theorem found {ws f s fuel pc m p n op} (valid : Valid s f)
    (ok : seek ws f fuel pc m = .found p n op) :
    Lead ws pc (mark s m) p (mark s n) ∧ fetch ws p = some op := by
  induction fuel generalizing pc m with
  | zero => contradiction
  | succ fuel ih =>
    rw [seek] at ok
    split at ok
    · contradiction
    rename_i a code
    split at ok
    · rename_i h
      have next := ih ok
      exact ⟨.step code (go h s) next.1,next.2⟩
    · rename_i k y no h
      split at ok
      · contradiction
      rename_i v hv
      rw [← valid k v hv] at ok
      have next := ih ok
      exact ⟨.step code (test h s) next.1,next.2⟩
    · cases ok; exact ⟨.same,code⟩

-- A meeting must be insensitive to its numeric PC and have a single
-- fall-through continuation (except for RET). Reject ADR and BR.
def stable : Op → Bool
  | .act (.adr ..) => false
  | .act _ | .loadByte .. | .storePost .. | .output64 .. | .pairStore .. |
    .pairStoreW .. | .ret => true
  | _ => false

theorem fall {pc e s op j t} (ok : stable op = true)
    (h : next e pc s op = some (j,t)) (q : Nat) :
    j = pc+1 ∧ op ≠ .ret ∧ next e q s op = some (q+1,t) := by
  cases op <;> try contradiction
  case act a =>
    have same : exec e q s a = exec e pc s a := by
      cases a <;> first | rfl | contradiction
    simp only [next,Option.map_eq_some_iff,Prod.mk.injEq] at h
    obtain ⟨_,ha,rfl,rfl⟩ := h
    exact ⟨rfl,by intro h; contradiction,by simp [next,same,ha]⟩

end ArmBlock.Route
