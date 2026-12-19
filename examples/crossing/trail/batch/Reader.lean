-- @ref LLP 0049.017.011#moving-data-across-branches
namespace Trail
open ArmBlock Laser.Portable

structure Code where
  words : ArmBlock.Words
  source : Definition
  frame : Frame
  location? : String → Option Nat

def reader : Code :=
  ⟨Laser.Dispatch.words,primary,⟨gpr.contains,simd.contains,nzcv⟩,
    position? Laser.Dispatch.words Laser.Dispatch.labels machineLabels⟩
end Trail
