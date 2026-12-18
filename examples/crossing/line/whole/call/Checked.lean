-- @ref LLP 0049.019.007#revised-experiment
import Through
import Space
namespace Line.Edit.Joint
open ArmBlock ArmBlock.Link Laser.Portable
set_option maxRecDepth 8192

-- The author selects the contract, independently of the linked code.
theorem supplied : Supplies requested caller.ops reservation := by
  unfold requested reservation
  supply

theorem checked (c : Case) (q : Fin 4294967296) (mark : Nat) (s : State)
    (lrOk : ReturnLink s) (entry : readyFor c s) (pos : W (s.r 7) = q.val) :
    ∃ t, Run caller linkedEntries 16384 (area c) (sourceCpu c s 16384 mark reservation) t ∧
      t.mem = delivered c q mark ∧
      t.mem 10000 = some (word (value c)) ∧ t.mem 10004 = some (view c q).n ∧
      t.mem 10008 = some (view c q).spec ∧ t.mem 10012 = some (W mark) := by
  obtain ⟨t,run,eq⟩ := through supplied (by decide) (by decide) (space c) lrOk entry pos mark
  exact ⟨t,run,eq,by rw [eq]; exact cells c q mark⟩

theorem possible (c : Case) (q : Fin 4294967296) :
    ∃ s, ReturnLink s ∧ readyFor c s ∧ W (s.r 7) = q.val :=
  ⟨(data c).args.set 7 q.val,by change 32768%4 = 0 ∧ 32768 < 18446744073709551616; decide,by cases c <;> exact ⟨by constructor <;> rfl,rfl,rfl⟩,
    Nat.mod_eq_of_lt q.isLt⟩

#print axioms supplied
#print axioms checked
#print axioms possible
end Line.Edit.Joint
