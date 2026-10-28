import Layout.Checker

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] address observability is an obligation, not an ISA renaming law.
namespace Layout.Obstructions
open Validator Arm64
set_option maxRecDepth 100000
set_option maxHeartbeats 0

def memory (words : Array (BitVec 32)) : Mem := fun a =>
  ((words[a.toNat/4]?.getD 0) >>> (8*(a.toNat%4))).setWidth 8

def initial (words : Array (BitVec 32)) : Arm64.State :=
  {mem := memory words, x := fun r => if r = 30 then 256 else 0}

/-- ADR x0,pool; B next; RET; cold RET; one unchanged literal word. -/
def adrOld : Array (BitVec 32) := #[0x10000080,0x14000001,0xd65f03c0,0xd65f03c0,0x12345678]
def adrNew : Array (BitVec 32) := #[0x10000060,0xd65f03c0,0xd65f03c0,0x12345678]
def adrCert : Certificate := {
  oldCodeWords := 4, newCodeWords := 3, oldEntry := 0, newEntry := 0
  blocks := #[⟨0,2,0,.deleteJump⟩,⟨2,1,1,.unchanged⟩,⟨3,1,2,.unchanged⟩]
  order := #[0,1,2], positions := #[0,1,2] }

theorem adr_checked : check adrOld adrNew adrCert = true := by decide +kernel
theorem adr_old_result : (run 3 (initial adrOld)).map (fun s => (s.pc,s.x 0)) =
    some (256,16) := by decide
theorem adr_new_result : (run 2 (initial adrNew)).map (fun s => (s.pc,s.x 0)) =
    some (256,12) := by decide

/-- A deleted entry jump shifts BL. The callee copies its link to x0. The
caller restores the external link from x1 before returning normally. -/
def callOld : Array (BitVec 32) :=
  #[0x14000001,0xaa1e03e1,0x94000003,0xaa0103fe,0xd65f03c0,0xaa1e03e0,0xd65f03c0]
def callNew : Array (BitVec 32) :=
  #[0xaa1e03e1,0x94000003,0xaa0103fe,0xd65f03c0,0xaa1e03e0,0xd65f03c0]
def callCert : Certificate := {
  oldCodeWords := 7, newCodeWords := 6, oldEntry := 0, newEntry := 0
  blocks := #[⟨0,1,0,.deleteJump⟩,⟨1,2,0,.unchanged⟩,⟨3,2,2,.unchanged⟩,⟨5,2,4,.unchanged⟩]
  order := #[0,1,2,3], positions := #[0,1,2,3] }

theorem call_checked : check callOld callNew callCert = true := by decide +kernel
theorem call_old_result : (run 7 (initial callOld)).map (fun s => (s.pc,s.x 0,s.x 30)) =
    some (256,12,256) := by decide
theorem call_new_result : (run 6 (initial callNew)).map (fun s => (s.pc,s.x 0,s.x 30)) =
    some (256,8,256) := by decide

end Layout.Obstructions
