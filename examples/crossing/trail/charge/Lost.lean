-- @ref LLP 0049.017.011#the-experiment-i-stand-behind
import Request
namespace Trail.Feed.Charge
open ArmBlock ArmBlock.Link Laser.Portable
set_option maxRecDepth 8192
set_option maxHeartbeats 3000000

-- The actual rejection meets the exit demand. A load through the
-- lost slot fails, and the register route computes the wrong output.
def lostSlot : Bool :=
  let start : Cpu := ⟨invalidArgs.set 30 32768,invalidEnv.read,16400,none⟩
  match Link.enter 16384 caller.origin caller.ops start with
  | none => false
  | some a =>
    let x := 18446744073709551615
    let m := (Wide.publish invalidEnv x).read
    Wide.checkWith (fun u => u.r 5 == 0 && selected.test x u && m 12288 == some 4294967295 &&
      match Link.resume 16384 caller.ops (a.back u m) with
      | none => caller.ops[5]? == some (.load 2 5 0)
      | some t => t.regs.r 3 == 8 && W (t.regs.r 2) == 4294967295)
      writer.words x [] invalidEnv 0 a.regs []

theorem noSlot : lostSlot = true ∧ ∀ c, ¬ Supplies c caller.ops := by
  refine ⟨by decide +kernel,?_⟩
  intro c supply
  obtain ⟨a,_,_,_,_,_,_,post⟩ := supply invalidArgs 16384 caller.origin invalidEnv.read
    (by decide) (by decide) (by decide) (by decide)
  exact (by decide : 0 ≠ 12288) (post (invalidArgs.set 5 0)).1

#print axioms noSlot
end Trail.Feed.Charge
