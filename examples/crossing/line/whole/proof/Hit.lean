-- @ref LLP 0049.019.004#one-proof-for-generated-blocks
import Dispatch
import Tail
import Tiny
namespace Line.Search
open ArmBlock
set_option maxHeartbeats 2000000

variable {i : Input} {s : State} {ws : Words}

theorem short (c : Layout ws) (v : Ready i) (a : Args i s) (n : i.n < 8) :
    ∃ t, Runs ws i.env 99 s 94 t ∧ Result i t := by
  let t := s.flags (compare32 i.n 4)
  have run : segment i.env 99 s [.cmp 2 (.imm 4)] = some t := by
    simp [segment,exec,State.low,Operand.get,a.used,t,show W 4 = 4 by decide]
  have args : Args i t := ⟨a.line,a.cap,a.used,a.pos,a.out,a.free⟩
  have f : t.f = compare32 i.n 4 := rfl
  by_cases b : i.n < 4
  · obtain ⟨_,r,out⟩ := tiny c v args b
    exact ⟨_, (compose c.small run).thenRun (.step c.tiny (by simp [next,f,low,b]) r), out⟩
  · obtain ⟨_,r,out⟩ := pairs c v args (by omega) n
    exact ⟨_, (compose c.small run).thenRun (.step c.tiny (by simp [next,f,low,b]) r), out⟩

theorem run (c : Layout ws) (a : Args i s) (ready : i.ok → Ready i) :
    ∃ t, Runs ws i.env 0 s 94 t ∧ Result i t := by
  obtain ⟨u,r,args⟩ := validate c a
  by_cases valid : i.ok
  · rw [ite_eq_left valid] at r
    have v := ready valid
    obtain ⟨t,steps,inputs,cl⟩ := classify c args
    by_cases small : i.n < 8
    · rw [ite_eq_left small] at steps
      obtain ⟨_,last,out⟩ := short c v inputs small
      exact ⟨_, r.thenRun (steps.thenRun last), out⟩
    · rw [ite_eq_right small] at steps
      obtain ⟨_,search,w⟩ := descend c inputs v (by omega) cl
      obtain ⟨_,last,out⟩ := tail c v w
      exact ⟨_, r.thenRun (steps.thenRun (search.thenRun last)), out⟩
  · rw [ite_eq_right valid] at r
    have err : Runs ws i.env 97 u 98 (u.set 2 4294967295) := compose c.invalid rfl
    refine ⟨_, r.thenRun (err.thenRun (.step c.abort rfl .same)), ?_, args.out, args.free⟩
    rw [Input.spec, ite_eq_right valid]
    rfl

-- Stop exactly at the return instruction. RET's execution, ABI entry
-- and exit, and correspondence to the real ISA remain outside the model.
theorem correct (c : Layout ws) (a : Args i s) (ready : i.ok → Ready i) :
    ∃ t, Runs ws i.env 0 s 96 t ∧ fetch ws 96 = some .ret ∧
      t.r 0 = 0 ∧ t.result = some i.spec := by
  obtain ⟨u,r,out⟩ := run c a ready
  have ok : X i.env.output = i.env.output := Nat.mod_eq_of_lt (by have := i.slot; omega)
  have done : segment i.env 94 u finish =
      some ({u with result := some i.spec}.set 0 0) := by
    simp [finish,segment,exec,Addr.get,State.low,out.free,out.out,out.value,ok,guard]
  exact ⟨_, r.thenRun (compose c.output done), c.ret, rfl, rfl⟩
end Line.Search
