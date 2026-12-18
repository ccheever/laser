-- @ref LLP 0049.019.005#check-both-uses
import Carry
namespace Line.Inline
open ArmBlock Laser.Dispatch
set_option maxHeartbeats 2000000
set_option maxRecDepth 8192

-- A vector-only sequence cannot change the pending scalar connection.
def vectorOnly : Action → Bool
  | .transposeEven .. | .table .. | .vectorAdd .. | .dup .. => true
  | _ => false

theorem keepScalar (xs : List Action) (e : Env) (pc : Nat) (s : State)
    (ok : xs.all vectorOnly = true) :
    ∃ t, segment e pc s xs = some t ∧ t.r = s.r := by
  induction xs generalizing pc s with
  | nil => exact ⟨s,rfl,rfl⟩
  | cons a xs ih =>
    simp only [List.all_cons,Bool.and_eq_true] at ok
    have step : ∃ t, exec e pc s a = some t ∧ t.r = s.r := by
      have allowed := ok.1
      cases a <;> simp only [vectorOnly, Bool.false_eq_true] at allowed
      all_goals exact ⟨_,rfl,rfl⟩
    obtain ⟨u,h,k⟩ := step
    obtain ⟨t,run,kept⟩ := ih (pc+1) u ok.2
    exact ⟨t,by rw [segment,h]; exact run,kept.trans k⟩

def between : List Action :=
  [.transposeEven 0 0 4, .transposeEven 1 1 5, .transposeEven 2 2 6, .transposeEven 3 3 7,
   .table 4 4 31, .table 5 5 31, .table 6 6 31, .table 7 7 31,
   .vectorAdd 0 0 4, .vectorAdd 1 1 5, .vectorAdd 2 2 6, .vectorAdd 3 3 7, .dup 29 8]

theorem broadcastAt (e : Env) (u : State) (pass : X (u.r 16) ≤ u.low 5)
    (src : Nat) (word : fetch words 69 = some (.act (.dup 28 src))) :
    ∃ v, Runs words e 54 u 70 v ∧ v.v 28 = ⟨u.low src,u.low src,u.low src,u.low src⟩ := by
  let flags : Flags := ⟨X (u.r 16) == u.low 5,decide (X (u.r 16) ≥ u.low 5)⟩
  let s := u.flags flags
  have skip : flags.test .hi = false := by
    simp [flags,Flags.test]
    omega
  have branch : Runs words e 54 u 56 s :=
    .step (a:=.act (.cmpExtended 16 5)) (by decide +kernel) rfl
      (.step (a:=.branch .hi 125) (by decide +kernel)
        (by change next e 55 s (.branch .hi 125) = some (56,s); simp [next,s,State.flags,skip]) .same)
  obtain ⟨t,h,k⟩ := keepScalar between e 56 s (by decide)
  have mid : Runs words e 56 s 69 t := compose (by decide +kernel) h
  let x := t.low src
  refine ⟨t.vec 28 ⟨x,x,x,x⟩,branch.thenRun (mid.thenRun (.step word rfl .same)),?_⟩
  simp [State.vec,x,State.low,k,s,State.flags]

-- If the full sum passes the unsigned limit, its first part fits W.
-- The selected low word is exact on the path that actually reads it.
theorem broadcast (e : Env) (s : State)
    (pass : sum s (first.total s) ≤ W (s.r 5)) :
    ∃ v, Runs words e 40 s 70 v ∧
      v.v 28 = ⟨first.total s,first.total s,first.total s,first.total s⟩ := by
  obtain ⟨t,u,r,h,k,ans⟩ := pair e s actual linked
  have eq : actual = first.d := by decide +kernel
  rw [eq,h.d] at ans
  have small : first.total s < 4294967296 := by unfold sum W at pass; omega
  have fit : X (u.r 16) ≤ u.low 5 := by
    rw [ans]
    simp only [State.low,k.kept 5 (by decide +kernel),h.kept 5 (by decide),ite_eq_right (by decide : (5:Nat) ≠ 31)]
    unfold X sum W at *
    omega
  obtain ⟨v,run,a⟩ := broadcastAt e u fit 12 (by decide +kernel)
  have value : u.low 12 = first.total s := by
    have kept : u.r 12 = t.r first.d := k.kept 12 (by decide +kernel)
    simp only [State.low,ite_eq_right (by decide : (12:Nat) ≠ 31),kept,h.d]
    unfold W X
    omega
  exact ⟨v,r.thenRun run,by rw [a,value]⟩
#print axioms broadcast
end Line.Inline
