-- @ref LLP 0049.019.007#revised-experiment
import Storage
import Request
namespace Line.Edit.Joint
open ArmBlock ArmBlock.Link Laser.Portable
set_option maxRecDepth 8192

-- One inhabited placement for every supported line case. The
-- conditional theorem also accepts other disjoint stack intervals.
theorem space (c : Case) : Separated caller linkedEntries 16384 (16384+reservation) (area c) := by
  have start : 16384+reservation ≤ caller.origin := by decide +kernel
  have others : ∀ a ∈ linkedEntries, 16384+reservation ≤ a.origin := by
    intro a h
    simp only [linkedEntries,List.mem_cons,List.not_mem_nil,or_false] at h
    rcases h with rfl|rfl <;> decide +kernel
  have size : (data c).cap ≤ 52 := by cases c <;> decide
  have reserved : 16384 ≤ 16384+reservation := by decide
  refine ⟨by decide,by decide,.inl start,fun a h => .inl (others a h),?_⟩
  intro p h
  unfold area at h
  have lim : p+4 ≤ 10016 := by omega
  exact ⟨h.1,by omega,.inl (by omega),.inl (by omega),fun a h =>
    .inl (Nat.le_trans (by omega : p+4 ≤ 16384+reservation) (others a h))⟩

end Line.Edit.Joint
