-- @ref LLP 0049.019.007#revised-experiment
import Wide
namespace ArmBlock.Inputs
set_option maxHeartbeats 2000000

-- Which registers of a concrete trace are known? An unknown read
-- stops the proof. It never gets the value in the concrete fixture.
structure Mask where
  r : Nat → Bool
  w : Nat → Bool
  v : Nat → Bool
  f : Bool

def Mask.set (m : Mask) (d : Nat) := {m with r := fun j => j == d || m.r j, w := fun j => j == d || m.w j}
def Mask.vec (m : Mask) (d : Nat) := {m with v := fun j => j == d || m.v j}
def Mask.flags (m : Mask) := {m with f := true}
def Mask.offset (m : Mask) : Addr → Bool
  | .index j _ => m.r j
  | _ => true
def Mask.arg (m : Mask) : Operand → Bool
  | .imm _ => true
  | .lsl j _ | .lsr j _ => m.r j
  | .uxtw j _ => m.w j

def Mask.narrow (m : Mask) : Operand → Bool
  | .lsl j _ => m.w j
  | o => m.arg o

def Mask.width (m : Mask) (wide : Bool) := if wide then m.r else m.w

def needs (m : Mask) : Action → Bool
  | .nop | .mov .. => true
  | .copyWide _ a => m.r a
  | .copy _ a | .clz _ a | .keepWord a _ _
  | .dup _ a | .adds32 _ a _ | .subs32 _ a _ => m.w a
  | .adr _ off => m.offset off
  | .loadPost _ a off | .loadWW _ _ a off | .load _ a off
  | .loadQ _ a off | .loadQQ _ _ a off => m.r a && m.offset off
  | .store d a off => m.w d && m.r a && m.offset off
  | .longPairs _ a | .sumDouble _ a | .lowDouble _ a | .dupLast _ a
  | .sum _ a | .lowLane _ a => m.v a
  | .addDouble _ a b | .vectorCmp _ _ a b | .transposeEven _ a b
  | .table _ a b | .vectorAdd _ a b => m.v a && m.v b
  | .insertDouble d a _ => m.v d && m.r a
  | .shr _ a b | .and32 _ a b => m.w a && m.w b
  | .orShift _ a b _ => m.r a && m.r b
  | .cmpExtended a b => m.r a && m.w b
  | .add _ _ a rhs => m.r a && m.arg rhs
  | .sub wide _ a rhs => m.width wide a && (if wide then m.arg rhs else m.narrow rhs)
  | .cmp a rhs => m.w a && m.narrow rhs
  | .select wide _ a b _ => m.f && m.width wide a && m.width wide b
  | .ccmp a b _ _ | .csneg _ a b _ => m.f && m.w a && m.w b
  | .csinc _ a b _ => m.f && (a == 31 || m.w a) && (b == 31 || m.w b)

def after (m : Mask) : Action → Mask
  | .nop | .store .. => m
  | .loadPost d a _ | .loadWW d a _ _ => (m.set d).set a
  | .loadQQ d e _ _ => (m.vec d).vec e
  | .longPairs d _ | .sumDouble d _ | .dupLast d _ | .sum d _ | .dup d _
  | .addDouble d _ _ | .insertDouble d _ _ | .loadQ d _ _
  | .vectorCmp _ d _ _ | .transposeEven d _ _ | .table d _ _ | .vectorAdd d _ _ => m.vec d
  | .copyWide d _ | .copy d _ | .clz d _ | .keepWord d _ _ | .mov d _
  | .load d _ _ | .lowDouble d _ | .lowLane d _ | .adr d _ | .orShift d _ _ _
  | .shr d _ _ | .add _ d _ _ | .sub _ d _ _ | .and32 d _ _
  | .select _ d _ _ _ | .csneg d _ _ _ | .csinc d _ _ _ => m.set d
  | .adds32 d _ _ | .subs32 d _ _ => (m.set d).flags
  | .cmp .. | .cmpExtended .. | .ccmp .. => m.flags

structure Same (m : Mask) (s t : State) : Prop where
  r : ∀ j, m.r j = true → t.r j = s.r j
  w : ∀ j, m.w j = true → W (t.r j) = W (s.r j)
  v : ∀ j, m.v j = true → t.v j = s.v j
  f : m.f = true → t.f = s.f
  result : t.result = s.result

variable {m : Mask} {s t : State}
theorem Same.set (h : Same m s t) (d x) : Same (m.set d) (s.set d x) (t.set d x) := by
  refine ⟨fun j b => ?_,fun j b => ?_,h.v,h.f,h.result⟩
  all_goals by_cases eq : j = d
  · simp [State.set,eq]
  · simp [State.set,eq,h.r j (by simpa [Mask.set,eq] using b)]
  · simp [State.set,eq]
  · simp [State.set,eq,h.w j (by simpa [Mask.set,eq] using b)]

theorem Same.vec (h : Same m s t) (d x) : Same (m.vec d) (s.vec d x) (t.vec d x) := by
  refine ⟨h.r,h.w,fun j b => ?_,h.f,h.result⟩
  by_cases eq : j = d
  · simp [State.vec,eq]
  · simp [State.vec,eq,h.v j (by simpa [Mask.vec,eq] using b)]

theorem Same.flags (h : Same m s t) (f) : Same m.flags (s.flags f) (t.flags f) :=
  ⟨h.r,h.w,h.v,fun _ => rfl,h.result⟩

theorem Same.offset (h : Same m s t) (o : Addr) (a) (ok : m.offset o = true) :
    o.get t a = o.get s a := by
  cases o <;> simp only [Mask.offset] at ok <;> simp [Addr.get,h.r,ok]

theorem Same.arg (h : Same m s t) (o : Operand) (w) (ok : m.arg o = true) :
    o.get t w = o.get s w := by
  cases o <;> simp only [Mask.arg] at ok <;> simp [Operand.get,h.r,h.w,ok]

theorem Same.narrow (h : Same m s t) (o : Operand) (ok : m.narrow o = true) :
    W (o.get t false) = W (o.get s false) := by
  cases o
  case lsl b k =>
    have eq := h.w b ok
    simp only [Operand.get,W] at *
    rw [Nat.mul_mod,eq,← Nat.mul_mod]
  all_goals apply congrArg W; apply h.arg; exact ok

theorem difference {a b c d} (l : W a = W b) (r : W c = W d) :
    W (a + 18446744073709551616 - X c) = W (b + 18446744073709551616 - X d) := by
  have lemma (x y : Nat) :
      W (x + 18446744073709551616 - X y) = W (W x + 4294967296 - W y) := by
    have bound : X y < 18446744073709551616 := Nat.mod_lt _ (by decide)
    have eq : W (X y) = W y := Nat.mod_mod_of_dvd y (by decide)
    unfold W at *
    omega
  rw [lemma,lemma b,l,r]

theorem Same.load (h : Same m s t) (e : Env) (p) : e.load t p = e.load s p := by
  simp [Env.load,h.result]

theorem Same.quad (h : Same m s t) (e : Env) (p) : e.quad t p = e.quad s p := by
  simp [Env.quad,h.load]

theorem Same.action {a e pc u} (h : Same m s t) (ok : needs m a = true)
    (run : exec e pc s a = some u) :
    ∃ v, exec e pc t a = some v ∧ Same (after m a) u v := by
  cases a <;> simp only [needs,Bool.and_eq_true] at ok
  case csinc d a b c =>
    have low (j : Nat) (guard : (j == 31 || m.w j) = true) : t.low j = s.low j := by
      simp only [Bool.or_eq_true,beq_iff_eq] at guard
      rcases guard with rfl | eq
      · rfl
      · simp [State.low,h.w j eq]
    simp only [exec,h.f ok.1.1,low a ok.1.2,low b ok.2] at run ⊢
    cases run
    exact ⟨_,rfl,h.set _ _⟩
  case' sub wide d i o =>
    cases wide <;> simp only [Mask.width,Bool.false_eq_true,ite_true,ite_false] at ok
    case false =>
      have eq := difference (h.w i ok.1) (h.narrow o ok.2)
      simp only [exec,clip,Bool.false_eq_true,ite_false,eq] at run ⊢
      cases run
      exact ⟨_,rfl,h.set _ _⟩
  case' select wide d i j cond =>
    cases wide <;> simp only [Mask.width,Bool.false_eq_true,ite_true,ite_false] at ok
    case false =>
      simp only [exec,clip,Bool.false_eq_true,ite_false,h.f ok.1.1,apply_ite W,
        h.w i ok.1.2,h.w j ok.2] at run ⊢
      cases run
      exact ⟨_,rfl,h.set _ _⟩
  all_goals repeat' first | obtain ⟨⟨a,b⟩,c⟩ := ok | obtain ⟨a,b⟩ := ok
  all_goals simp_all only [exec,after,State.low,h.r,h.w,h.v,h.f,h.narrow,h.arg,h.offset,h.load,h.quad,h.result,
    Option.bind_eq_bind,Option.pure_def,Option.bind_eq_some_iff,Option.some.injEq]
  all_goals try
    subst u
    refine ⟨_,rfl,?_⟩
    repeat' first | apply Same.set | apply Same.vec | apply Same.flags
    exact h
  case loadPost | load | loadQ | loadQQ | loadWW =>
    repeat' first | obtain ⟨x,hx,y,hy,rfl⟩ := run | obtain ⟨x,hx,rfl⟩ := run
    simp_all only [Option.some.injEq,exists_eq_left']
    repeat' first | apply Same.set | apply Same.vec
    exact h
  case store =>
    obtain ⟨x,hx,rfl⟩ := run
    exact ⟨_,⟨x,hx,rfl⟩,h.r,h.w,h.v,h.f,rfl⟩
end ArmBlock.Inputs
