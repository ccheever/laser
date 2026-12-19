-- @ref LLP 0049.019.007#trail-caller
import Facts
import Legs
namespace Trail.Refusal
open ArmBlock ArmBlock.Link Laser.Portable
set_option maxHeartbeats 3000000
set_option maxRecDepth 8192

-- On an invalid starting length, inspect the *actual* reader state
-- using the writer's final registers. Keep a bad link non-executing.
def leaves (expected : Nat) : Bool :=
  let start : Cpu := ⟨invalidArgs.set 30 32768,invalidEnv.read,16400,none⟩
  match Link.enter 16384 caller.origin caller.ops start with
  | none => false
  | some a =>
    let saved := (Wide.publish invalidEnv 18446744073709551615).read
    Wide.checkWith (fun u =>
      match Link.resume 16384 caller.ops (a.back u saved) with
      | none => false
      | some b =>
        let e : Env := ⟨reader.origin,b.mem,12296⟩
        b.regs.r 0 == 8192 && W (b.regs.r 1) == 3 && b.regs.r 3 == 12296 &&
        W (b.regs.r 2) == expected &&
        Trace.seek reader.words Wide.exit (Wide.returned reader.words expected)
          128 true e 0 b.regs [])
      writer.words 18446744073709551615 [] invalidEnv 0 a.regs []

theorem wrongReturn :
    -- The ordinary writer result is correct, even on this path.
    Wide.checkWith (fun _ => true) writer.words 18446744073709551615 [] invalidEnv 0 invalidArgs [] = true ∧
    -- Requiring the same low half in x6 reveals the clobber.
    Wide.checkWith (fun u => W (u.r 6) == 4294967295) writer.words 18446744073709551615 []
      invalidEnv 0 invalidArgs [] = false ∧
    leaves 0 = true ∧ leaves 4294967295 = false := by decide +kernel

#print axioms wrongReturn
end Trail.Refusal
