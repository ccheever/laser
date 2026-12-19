-- @ref LLP 0049.019.005#reach-the-producer-on-every-path
import Live
namespace ArmBlock.Gate
open Laser.Portable

-- For any author-supplied partition, allow a drop in rank only
-- when leaving the named point. The other edges are decoded as
-- in Live, including fallthrough and unknown indirect transfers.
-- Decoding the gate establishes no instruction effect. A caller
-- claiming a particular producer has to prove its code and state.
def check (ws : Words) (rank : Live.Phase) (gate : Nat) : Bool :=
  (List.range ws.length).all fun pc =>
    match fetch ws pc with
      | some op => pc == gate || Live.forward rank pc op
      | none => false

variable {ws : Words} {rank : Live.Phase} {gate pc k j : Nat}
  {e : Env} {s t u : State} {w v : Writes} {a : Op}

theorem edge (ok : check ws rank gate = true) (f : fetch ws pc = some a)
    (ne : pc ≠ gate) : Live.forward rank pc a = true := by
  have b : pc < ws.length := by
    apply Classical.byContradiction
    intro h
    simp [fetch,List.getElem?_eq_none (Nat.le_of_not_lt h)] at f
  have h := List.all_eq_true.mp ok pc (List.mem_range.mpr b)
  simpa [f,ne] using h

def Via (ws : Words) (gate : Nat) (e : Env) (pc : Nat) (s : State)
    (w : Writes) (k : Nat) (t : State) :=
  ∃ before mid rest, w = before ++ rest ∧ Edit.Runs ws e pc s before gate mid ∧
    Edit.Runs ws (Edit.replay e before) gate mid rest k t

theorem extend (one : Edit.Runs ws e pc s v j u)
    (more : Via ws gate (Edit.replay e v) j u w k t) :
    Via ws gate e pc s (v++w) k t := by
  obtain ⟨before,mid,rest,rfl,p,q⟩ := more
  exact ⟨v++before,mid,rest,(List.append_assoc ..).symm,one.thenRun p,
    by rw [Edit.replay_append]; exact q⟩

theorem start (run : Edit.Runs ws e pc s w k t)
    (later : pc ≠ gate → Via ws gate e pc s w k t) : Via ws gate e pc s w k t := by
  by_cases eq : pc = gate
  · subst pc
    exact ⟨[],s,w,rfl,.same,run⟩
  · exact later eq

theorem through (ok : check ws rank gate = true) (run : Edit.Runs ws e pc s w k t)
    (drop : rank k < rank pc) : Via ws gate e pc s w k t := by
  induction run with
  | same => exact False.elim ((Nat.lt_irrefl _) drop)
  | plain f move rest ih =>
    apply start (.plain f move rest)
    intro ne
    obtain ⟨before,mid,more,eq,p,q⟩ := ih
      (Nat.lt_of_lt_of_le drop (Live.progress (edge ok f ne) move))
    exact ⟨before,mid,more,eq,.plain f move p,q⟩
  | store f empty addr align bound rest ih =>
    apply start (.store f empty addr align bound rest)
    intro ne
    refine extend ?_ (ih (Nat.lt_of_lt_of_le drop (by simpa [Live.forward] using edge ok f ne)))
    rw [← List.append_nil (Edit.pair ..)]
    exact .store f empty addr align bound .same
  | storeW f empty addr align bound rest ih =>
    apply start (.storeW f empty addr align bound rest)
    intro ne
    refine extend ?_ (ih (Nat.lt_of_lt_of_le drop (by simpa [Live.forward] using edge ok f ne)))
    rw [← List.append_nil (Edit.pairW ..)]
    exact .storeW f empty addr align bound .same
  | storeAt f empty addr ne align bound rest ih =>
    apply start (.storeAt f empty addr ne align bound rest)
    intro away
    obtain ⟨before,mid,more,rfl,p,q⟩ := ih
      (Nat.lt_of_lt_of_le drop (by simpa [Live.forward] using edge ok f away))
    exact ⟨_::before,mid,more,rfl,.storeAt f empty addr ne align bound p,q⟩
  | storePost f empty align bound rest ih =>
    apply start (.storePost f empty align bound rest)
    intro ne
    obtain ⟨before,mid,more,rfl,p,q⟩ := ih
      (Nat.lt_of_lt_of_le drop (by simpa [Live.forward] using edge ok f ne))
    exact ⟨_::before,mid,more,rfl,.storePost f empty align bound p,q⟩

-- If a successful run ends at or beyond the end of a straight-line
-- segment, factor that exact segment out of the execution.
theorem suffix {ops} (run : Edit.Runs ws e pc s w k t)
    (code : matchesAt ws pc ops = true) (done : segment e pc s ops = some u)
    (past : pc + ops.length ≤ k) : Edit.Runs ws e (pc + ops.length) u w k t := by
  induction ops generalizing pc s with
  | nil =>
    simp only [segment,Option.some.injEq] at done
    subst u
    exact run
  | cons a rest ih =>
    simp only [matchesAt,Bool.and_eq_true,decide_eq_true_eq] at code
    rw [segment] at done
    cases ex : exec e pc s a with
    | none => rw [ex] at done; contradiction
    | some v =>
      rw [ex] at done
      rw [List.length_cons,show pc+(rest.length+1) = pc+1+rest.length by omega] at past ⊢
      cases run with
      | same => omega
      | plain f move more =>
        rw [code.1] at f
        cases f
        simp only [next,ex,Option.map_some,Option.some.injEq,Prod.mk.injEq] at move
        obtain ⟨rfl,rfl⟩ := move
        exact ih more code.2 done past
      | storeAt f _ addr ne =>
        rw [code.1] at f
        cases f
        simp [exec,guard,addr,ne] at ex
        contradiction
      | store f | storeW f | storePost f => rw [code.1] at f; cases f

end ArmBlock.Gate
