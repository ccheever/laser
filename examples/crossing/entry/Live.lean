-- @ref LLP 0049.019.005#reuse-facts-through-memory-edits
import ArmEdit
namespace ArmBlock.Live

-- An author can supply a non-contiguous region. In the common case
-- only two cuts are needed. Phase one protects the selected frame.
abbrev Phase := Nat → Nat

def interval (first limit : Nat) : Phase := fun pc =>
  if pc < first then 0 else if pc < limit then 1 else 2

-- An unknown computed destination could be anywhere, including
-- before the start. The only unconditional lower bound is zero.
def forward (rank : Phase) (pc : Nat) (op : Op) : Bool :=
  let ok := fun k => decide (rank pc ≤ rank k)
  match op with
  | .ret => true
  | .jump k => ok k
  | .zero _ k | .nonzero _ k | .branch _ k => ok k && ok (pc+1)
  | .indirect _ => rank pc == 0
  | _ => ok (pc+1)

-- Demand total decoding, even outside the protected interval.
def check (ws : Words) (rank : Phase) (f : Frame) : Bool :=
  (List.range ws.length).all fun pc =>
    let op := fetch ws pc
    (rank pc != 1 || f.allow op) &&
      match op with
      | some a => forward rank pc a
      | none => false

variable {ws : Words} {rank : Phase} {f : Frame} {pc k : Nat}
  {e : Env} {s t : State} {a : Op}

theorem atWord (ok : check ws rank f = true) (read : fetch ws pc = some a) :
    (rank pc = 1 → f.allow (some a) = true) ∧ forward rank pc a = true := by
  have bound : pc < ws.length := by
    apply Classical.byContradiction
    intro h
    simp [fetch,List.getElem?_eq_none (Nat.le_of_not_lt h)] at read
  have h := List.all_eq_true.mp ok pc (List.mem_range.mpr bound)
  simp only [read,Bool.and_eq_true] at h
  exact ⟨fun live => by simpa [live] using h.1,h.2⟩

theorem progress (edge : forward rank pc a = true)
    (step : next e pc s a = some (k,t)) : rank pc ≤ rank k := by
  cases a <;> simp only [forward,Bool.and_eq_true,decide_eq_true_eq,beq_iff_eq] at edge
    <;> simp only [next,Option.map_eq_some_iff,Option.bind_eq_bind,
      Option.bind_eq_some_iff,Option.pure_def,Option.some.injEq,Prod.mk.injEq] at step
  case ret | loadByte | storePost | output64 | pairStore | pairStoreW => contradiction
  case indirect => rw [edge]; exact Nat.zero_le _
  case act => obtain ⟨_,_,rfl,_⟩ := step; exact edge
  case jump => rw [← step.1]; exact edge
  all_goals rw [← step.1]; split <;> first | exact edge.1 | exact edge.2

def Carries (rank : Phase) (f : Frame) (pc : Nat) (s : State) (k : Nat) (t : State) :=
  rank pc ≤ rank k ∧ (rank pc = 1 → rank k = 1 → f.kept s t)

theorem chain {j : Nat} {u : State}
    (one : Carries rank f pc s k t) (rest : Carries rank f k t j u) :
    Carries rank f pc s j u := by
  refine ⟨Nat.le_trans one.1 rest.1, fun p q => ?_⟩
  have middle : rank k = 1 := Nat.le_antisymm (q ▸ rest.1) (p ▸ one.1)
  exact (one.2 p middle).chain (rest.2 middle q)

-- The rank inequalities come from the fetched control transfers.
-- No trace-membership premise, memory substitution or new execution
-- relation is needed at a use site.
theorem through {w} (ok : check ws rank f = true)
    (run : Edit.Runs ws e pc s w k t) : Carries rank f pc s k t := by
  have same (p : Nat) (u : State) : Carries rank f p u p u :=
    ⟨Nat.le_refl _,fun _ _ => ⟨fun _ _ => rfl,fun _ _ => rfl,fun _ => rfl⟩⟩
  induction run with
  | same => exact same _ _
  | plain read next _ ih =>
    obtain ⟨live,edge⟩ := atWord ok read
    exact chain ⟨progress edge next,fun p _ => Frame.permittedStep (live p) next⟩ ih
  | store read _ _ _ _ _ ih | storeW read _ _ _ _ _ ih | storeAt read _ _ _ _ _ _ ih =>
    have edge := (atWord ok read).2
    exact chain ⟨by simpa [forward] using edge,
      fun _ _ => ⟨fun _ _ => rfl,fun _ _ => rfl,fun _ => rfl⟩⟩ ih
  | storePost read _ _ _ _ ih =>
    obtain ⟨allowed,edge⟩ := atWord ok read
    exact chain ⟨by simpa [forward] using edge,
      fun p _ => scalarSet (allowed p) _⟩ ih

end ArmBlock.Live
