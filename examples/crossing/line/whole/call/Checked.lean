-- @ref LLP 0049.019.007#revised-experiment
import Through
namespace Line.Edit.Joint
open ArmBlock ArmBlock.Link Laser.Portable
set_option maxHeartbeats 2000000
set_option maxRecDepth 8192

-- One inhabited placement for every supported line case. The
-- conditional theorem also accepts other disjoint stack intervals.
theorem space (c : Case) : Separated caller linkedEntries 16384 (16384+32) (area c) := by
  have start : 16416 ≤ caller.origin := by decide +kernel
  have others : ∀ a ∈ linkedEntries, 16416 ≤ a.origin := by
    intro a h
    simp only [linkedEntries,List.mem_cons,List.not_mem_nil,or_false] at h
    rcases h with rfl|rfl <;> decide +kernel
  have size : (data c).cap ≤ 52 := by cases c <;> decide
  refine ⟨by decide,by decide,.inl start,fun a h => .inl (others a h),?_⟩
  intro p h
  unfold area at h
  have lim : p+4 ≤ 10016 := by omega
  exact ⟨h.1,by omega,.inl (by omega),.inl (by omega),fun a h =>
    .inl (Nat.le_trans (by omega : p+4 ≤ 16416) (others a h))⟩

def reload := caller.ops.contains (.load 2 6 4)
def clear := caller.ops.contains (.move 8 0)

theorem checked (c : Case) (q : Fin 4294967296) (mark : Nat) (s : State)
    (lrOk : ReturnLink s) (entry : readyFor c s) (pos : W (s.r 7) = q.val) :
    ∃ t, Run caller linkedEntries 16384 (area c) (sourceCpu c s 16384 mark) t ∧
      t.mem = delivered c q mark ∧
      t.mem 10000 = some (word (value c)) ∧ t.mem 10004 = some (view c q).n ∧
      t.mem 10008 = some (view c q).spec ∧ t.mem 10012 = some (W mark) := by
  have ops : caller.ops = schedule reload clear := by decide +kernel
  have safe : clear = true → reload = true := by decide +kernel
  obtain ⟨t,run,eq⟩ := through ops safe (by decide) (space c) lrOk entry pos mark
  exact ⟨t,run,eq,by rw [eq]; exact cells c q mark⟩

theorem possible (c : Case) (q : Fin 4294967296) :
    ∃ s, ReturnLink s ∧ readyFor c s ∧ W (s.r 7) = q.val :=
  ⟨(data c).args.set 7 q.val,by change 32768%4 = 0 ∧ 32768 < 18446744073709551616; decide,by cases c <;> exact ⟨by constructor <;> rfl,rfl,rfl⟩,
    Nat.mod_eq_of_lt q.isLt⟩

#print axioms checked
#print axioms possible
end Line.Edit.Joint
