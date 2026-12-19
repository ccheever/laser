-- @ref LLP 0049.017.010.002#revised-experiment
import Legs
import Clamp
namespace Two
open ArmBlock ArmBlock.Link Laser.Portable
set_option maxRecDepth 8192
def empty : Memory := fun _ => none
def parity (x : Nat) := W (W x &&& 1)

theorem small (x : Nat) : x%2%4294967296 = x%2 := by omega

theorem finish {area : Area} (live : area 516) (b : Cpu) (out : b.regs.r 1 = 516) (clean : b.regs.result = none) :
    ∃ t, Leaf area peer0 b t [] ∧ t.regs.r 0 = 0 ∧ t.regs.r 29 = b.regs.r 29 ∧
      t.regs.r 30 = b.regs.r 30 ∧ scratch.kept b.regs t.regs ∧
      t.mem = update b.mem 516 (parity (b.regs.r 0)) := by
  let e : Env := ⟨peer0.origin,empty,516⟩
  let op : List Action := [.mov 8 1,.and32 0 0 8,.store 0 1 (.plus 0),.mov 0 0]
  let x := parity (b.regs.r 0)
  let u := {((b.regs.set 8 1).set 0 x).set 0 0 with result := some x}
  have done : ArmBlock.segment e 0 b.regs op = some u := by
    simp [ArmBlock.segment,op,exec,State.set,State.low,Addr.get,out,clean,e,guard,X,u,x,parity,W,small]
  have code : matchesAt peer0.words 0 op = true := by unfold op; decide +kernel
  have access : Access area e b := ⟨clean,fun _ _ h => by contradiction⟩
  refine ⟨b.back u (update b.mem 516 x),.narrow rfl access live (ArmBlock.compose code done)
    (by unfold op; decide +kernel) rfl,rfl,rfl,rfl,?_,rfl⟩
  refine ⟨fun j h => ?_,fun _ _ => rfl,fun bad => by contradiction⟩
  simp [scratch] at h
  simp [Cpu.back,u,State.set,show j ≠ 0 by omega,show j ≠ 8 by omega]

theorem portable (b : Cpu) :
    run b.mem 1 (initial b.regs.r peer0.source.params 0) peer0.source.body =
      .value (parity (b.regs.r 0)) := by
  simp [peer0,other0,run,tick,initial,Expr.eval,Math.apply,checked,word,W,parity,small]

end Two
