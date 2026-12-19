-- @ref LLP 0049.017.010.003#moving-machine-control-flow
import FlagsLink
namespace ArmBlock.Route
set_option maxRecDepth 4096
set_option maxHeartbeats 1200000

def forget : Sync → Sync
  | .shared => .shared
  | _ => .hidden

-- @ref LLP 0049.017.011#moving-blocks-between-proved-boundaries
-- Carry different flags through ordinary arithmetic and vector
-- operations only when changing those flags commutes with execution.
-- Instructions that test or update NZCV need their own argument.
def quiet : Op → Bool
  | .act (.cmp ..) | .act (.cmpExtended ..) | .act (.ccmp ..)
  | .act (.select ..) | .act (.csneg ..) | .act (.csinc ..)
  | .act (.adds32 ..) | .act (.subs32 ..) => false
  | .act (.load ..) | .act (.loadPost ..) | .act (.loadWW ..)
  | .act (.loadQ ..) | .act (.loadQQ ..) | .act (.adr ..) => false
  | _ => true

-- Compare W subtraction by the result it writes. This establishes
-- the extra flag fact irrespective of the next instruction or user.
def alternate : Op → Op → Option Sync
  | .act (.sub false d a (.imm k)), .act (.subs32 d' a' k') =>
    if d = d' ∧ a = a' ∧ k = k' ∧ d < 18 ∧ a < 18 ∧ k < 4294967296
    then some (.zero d) else none
  | _, _ => none

def pair (m : Sync) (a b : Op) : Option Sync :=
  if a = b ∧ stable a ∧ (m = .shared ∨ quiet a) then some (forget m)
  else alternate a b

variable {s t u : State} {m z : Sync} {e : Env} {a b : Op} {pc j : Nat}

theorem bank (h : At s t m) : At s t (forget m) := by
  cases m
  · exact h
  all_goals exact ⟨h.toBank,trivial⟩

theorem At.set (h : At s t m) (d x) :
    At (s.set d x) (t.set d x) (forget m) := by
  have data : Bank (s.set d x) (t.set d x) :=
    ⟨by simp [State.set,h.r],h.v,h.result⟩
  cases m
  · exact ⟨data,h.flags⟩
  all_goals exact ⟨data,trivial⟩

theorem At.publish (h : At s t m) (x : Nat) :
    At {s with result := some x} {t with result := some x} (forget m) := by
  have data : Bank {s with result := some x} {t with result := some x} := ⟨h.r,h.v,rfl⟩
  cases m
  · exact ⟨data,h.flags⟩
  all_goals exact ⟨data,trivial⟩

theorem other (link : pair m a b = some z) (no : ∀ op, a ≠ .act op) :
    b = a ∧ z = forget m := by
  unfold pair at link
  split at link
  · rename_i h
    exact ⟨h.1.symm,(Option.some.inj link).symm⟩
  · unfold alternate at link
    split at link
    · exact False.elim (no _ rfl)
    · contradiction

theorem sub_value (x k : Nat) (small : k < 4294967296) :
    W (x + 18446744073709551616 - X k) = subWord (W x) k := by
  rw [show X k = k by exact Nat.mod_eq_of_lt (by omega)]
  unfold subWord W
  omega

theorem sub_zero (x k : Nat) (small : k < 4294967296) :
    (W x == k) = (W (subWord (W x) k) == 0) := by
  apply Bool.eq_iff_iff.mpr
  simp only [beq_iff_eq,subWord,W]
  omega

theorem change (h : At s t m) (alt : alternate a b = some z)
    (run : next e pc s a = some (j,u)) (q : Nat) :
    j = pc+1 ∧ a ≠ .ret ∧ ∃ v, next e q t b = some (q+1,v) ∧ At u v z := by
  unfold alternate at alt
  split at alt
  · rename_i d r k d' r' k'
    split at alt
    · rename_i guards
      obtain ⟨rfl,rfl,rfl,dd,rr,small⟩ := guards
      cases alt
      simp only [next,exec,Operand.get,clip,Bool.false_eq_true,ite_false,
        Option.map_some,Option.some.injEq,Prod.mk.injEq,sub_value _ _ small] at run
      obtain ⟨rfl,rfl⟩ := run
      have narrow : t.low r = W (s.r r) := by simp [State.low,h.r,show r ≠ 31 by omega]
      refine ⟨rfl,by intro contra; contradiction,_,rfl,?_,?_⟩
      · rw [narrow]
        have data := (h.set d (subWord (W (s.r r)) k)).toBank
        exact ⟨data.r,data.v,data.result⟩
      · simp [Sync.holds,State.flags,State.low,State.set,compare32,h.r,
          show d ≠ 31 by omega,show r ≠ 31 by omega,sub_zero _ _ small]
    · contradiction
  · contradiction

theorem commute {op : Action} (useFlags : quiet (.act op) = true) (f : Flags) :
    exec e pc (s.flags f) op = (exec e pc s op).map (·.flags f) := by
  cases op <;> first | contradiction | rfl | skip
  case store d a o =>
    have offset : o.get (s.flags f) ((s.flags f).r a) = o.get s (s.r a) := by
      cases o <;> rfl
    simp only [exec,offset]
    have res : (s.flags f).result = s.result := rfl
    rw [res]
    cases hc : (s.result.isNone && o.get s (s.r a) == e.output) <;> rfl

theorem ordinary (h : At s t m) (link : pair m a b = some z)
    (run : next e pc s a = some (j,u)) (q : Nat) :
    j = pc+1 ∧ a ≠ .ret ∧ ∃ v, next e q t b = some (q+1,v) ∧ At u v z := by
  unfold pair at link
  split at link
  · rename_i guards
    obtain ⟨rfl,able,flags⟩ := guards
    cases link
    obtain ⟨fallthrough,more,step⟩ := fall able run q
    refine ⟨fallthrough,more,?_⟩
    cases m
    · rw [h.eq]; exact ⟨u,step,same u⟩
    all_goals
      have silent := flags.resolve_left (by intro eq; contradiction)
      cases a <;> try contradiction
      case act op =>
        simp only [next,Option.map_eq_some_iff,Prod.mk.injEq] at step
        obtain ⟨v,action,_,rfl⟩ := step
        refine ⟨v.flags t.f,?_,⟨⟨rfl,rfl,rfl⟩,trivial⟩⟩
        rw [h.toBank.eq,next,commute silent,action]
        rfl
  · exact change h link run q

end ArmBlock.Route
