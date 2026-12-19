-- @ref LLP 0049.017.011#the-experiment-i-stand-behind
import Request
namespace Trail.Feed.Charge
open ArmBlock ArmBlock.Link Laser.Portable
set_option maxHeartbeats 5000000
set_option maxRecDepth 8192

-- Use the entry bank after the real call, the writer's final state
-- and the actual published words. No native call through a bad edge.
def visitWith (ops : List CallOp) (s : State) (e : Env) (packet : Nat) (edits : Writes)
    (check : State → Option Cpu → Bool) : Bool :=
  let start : Cpu := ⟨s.set 30 32768,e.read,16400,none⟩
  match Link.enter 16384 caller.origin ops start with
  | none => false
  | some a =>
    let saved := (Wide.publish (Edit.replay e edits) packet).read
    Wide.checkWith (fun u => check u (Link.resume 16384 ops (a.back u saved)))
      writer.words packet edits e 0 a.regs []

def firstVisit (ops : List CallOp) (check : State → Option Cpu → Bool) :=
  visitWith ops Trail.args env answer log check

-- A projection that ignores the return state cannot justify this call.
def seven : Carrier := ⟨fun _ _ => 7⟩
theorem constantFails : firstVisit caller.ops (fun u _ => !seven.test answer u) = true := by
  decide +kernel

-- Even a different proof tactic cannot manufacture this certificate.
-- The universal exit rule covers publication of the actual sample value.
theorem noConstant : ¬ ∃ ep : Epilogue, ep.test = seven.test := by
  rintro ⟨ep,same⟩
  obtain ⟨_,_,_,_,_,t,_,_,_,_,_,_,_,claim⟩ :=
    ep.publish (e:=env) (s:=Trail.args.set 6 answer) (pc:=publishPC) (x:=answer)
      (by decide) rfl rfl rfl (by decide) (.inl rfl)
  rw [same] at claim
  exact (by decide : ¬ (decide (W 7 = W answer) = true)) claim

-- Kill the slot in the caller after installing the trail in x0.
-- The read now sees the first ID (8), and the output aliases the trail.
def movedSlot : List CallOp :=
  caller.ops.take 5 ++ [.move 5 0,.load 2 5 0] ++ caller.ops.drop 6

theorem wrongBase :
    firstVisit movedSlot (fun u b => u.r 5 == 12288 && match b with
      | none => false
      | some t => W (t.regs.r 2) == 8 && t.regs.r 3 == 8200) = true ∧
    ¬ Supplies cell movedSlot := by
  refine ⟨by decide +kernel,?_⟩
  intro supplies
  obtain ⟨a,entry,_,_,_,_,_,post⟩ := supplies Trail.args 16384 caller.origin env.read
    (by decide) (by decide) (by decide) (by decide)
  obtain ⟨keep,arrive⟩ := post Trail.args
  obtain ⟨b,step,_,_,value,_⟩ := arrive fareEnv.read 3 (by rw [keep]; rfl)
  have replay : ((Link.enter 16384 caller.origin movedSlot ⟨Trail.args,env.read,16400,none⟩).bind
      (fun c => Link.resume 16384 movedSlot
        (c.back (writer.frame.bank c.regs Trail.args) fareEnv.read))).map
      (fun t => W (t.regs.r 2)) = some 8 := rfl
  rw [entry] at replay
  change (Link.resume 16384 movedSlot (a.back (writer.frame.bank a.regs Trail.args)
    fareEnv.read)).map (fun t => W (t.regs.r 2)) = some 8 at replay
  rw [step] at replay
  exact (by decide : 8 ≠ 3) ((Option.some.inj replay).symm.trans value)

#print axioms constantFails
#print axioms noConstant
#print axioms wrongBase
end Trail.Feed.Charge
