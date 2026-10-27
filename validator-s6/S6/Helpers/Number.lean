import S6.Helpers.NumberIR
import S6.Helpers.NumberSourceJoint

-- @ref LLP 0002.003.001#8-the-s6-pilot — complete numeric joint from checked IR computation and exact source replay, with arbitrary callers.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Hoare Simple Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem number_entry_clear (contract : Joint.Entry.number_overflows a c entry) : NumberJoint.ClearLoans entry.loans := by
  obtain ⟨begin,finish,_,_,_,_,buf,first,last,available,_⟩ := contract
  constructor
  intro name member
  simp only [NumberJoint.sourceNames,List.mem_cons,List.mem_nil_iff,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact ScopeTemplate.machine_read_no_loan buf
  · exact ScopeTemplate.machine_read_no_loan first
  · exact ScopeTemplate.machine_read_no_loan last
  all_goals exact available _ (by decide)

theorem number_overflows_normal : Joint.Normal LaserFragment.fn_938 numberOverflows Joint.Entry.number_overflows := by
  intro a c entry ready contract
  letI : NumberJoint.ClearLoans entry.loans := number_entry_clear contract
  obtain ⟨begin,finish,source,pool,slice,inputs,bufRead,beginRead,endRead,available,mem,init⟩ := contract
  let data : NumberJoint.SourceData a c entry.context begin finish :=
    ⟨source,context_read_of_machine_read beginRead,context_read_of_machine_read endRead,
      context_read_of_machine_read bufRead,mem.symm,init.symm,Nat.le_of_lt slice.1,slice.2.1⟩
  obtain ⟨result,last,checked,frame,callers,meaning,effect⟩ := NumberJoint.ir_meaning a c begin finish ready source pool slice inputs
  obtain ⟨final,path,heap⟩ := NumberJoint.meaning_source_path data meaning
  refine ⟨[.bool result],last,.bool result,final,checked,frame,callers,path,?_,rfl,?_,?_,?_⟩
  · simp [numberOverflows]
  · exact (funext fun addr => (effect.2.2.2.2.1 addr (by simp)).1).trans
      (mem.trans (congrArg (fun h => h.mem) heap.symm))
  · exact (funext fun addr => (effect.2.2.2.2.1 addr (by simp)).2).trans
      (init.trans (congrArg (fun h => h.initialized) heap.symm))
  · simp [InoutsAgree,LaserFragment.fn_938]

theorem number_overflows_trap : Joint.Trap LaserFragment.fn_938 numberOverflows Joint.Entry.number_overflows := Joint.trap_of_normal number_overflows_normal

#print axioms number_entry_clear
#print axioms number_overflows_normal
#print axioms number_overflows_trap
end S6.Pilot
