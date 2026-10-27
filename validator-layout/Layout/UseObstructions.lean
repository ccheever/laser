import Layout.UseCertificate
import Layout.Obstructions

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] a fixed x30 slot discipline alone does not prevent aliases through scalar registers.
namespace Layout.AddressUse.Obstructions
open Validator Arm64

set_option maxRecDepth 100000
set_option maxHeartbeats 0

def scalarEnv : Env := fun r => if r.val = 30 then .link else .data

def kinds (e : Env) : Array Kind := ((List.finRange 31).map e).toArray

/-- Every explicit x30 use is BL, RET, or a fixed x6-slot save/restore.
The callee's ordinary load aliases its link slot through the entry value x1. -/
def aliasOld : Array (BitVec 32) :=
  #[0x14000001, 0xf90000de, 0x94000003, 0xf94000de, 0xd65f03c0,
    0xf90004de, 0xf9400020, 0xd65f03c0]
def aliasNew : Array (BitVec 32) :=
  #[0xf90000de, 0x94000003, 0xf94000de, 0xd65f03c0,
    0xf90004de, 0xf9400020, 0xd65f03c0]
def aliasCert : Certificate := {
  oldCodeWords := 8, newCodeWords := 7, oldEntry := 0, newEntry := 0
  blocks := #[⟨0,1,0,.deleteJump⟩, ⟨1,2,0,.unchanged⟩,
    ⟨3,2,2,.unchanged⟩, ⟨5,3,4,.unchanged⟩]
  order := #[0,1,2,3], positions := #[0,1,2,3] }

def aliasInitial (words : Array (BitVec 32)) : Arm64.State :=
  {mem := Layout.Obstructions.memory words,
    x := fun r => if r.val = 30 then 256 else if r.val = 6 then 4096
      else if r.val = 1 then 4104 else 0}

theorem alias_checked : Layout.check aliasOld aliasNew aliasCert = true := by decide +kernel
theorem alias_old_result : (run 8 (aliasInitial aliasOld)).map (fun s => (s.pc,s.x 0,s.x 30)) =
    some (256,12,256) := by decide +kernel
theorem alias_new_result : (run 7 (aliasInitial aliasNew)).map (fun s => (s.pc,s.x 0,s.x 30)) =
    some (256,8,256) := by decide +kernel

theorem alias_load_typechecks :
    checkRule #[0,8] scalarEnv (.memory true .x 0 1 (.offset 0))
      (.memory true .x 0 1 (.offset 0)) .load = true := by decide +kernel

def aliasUses : UseCertificate := {
  slots := #[0,8]
  templates := #[⟨kinds scalarEnv,.jump⟩,⟨kinds scalarEnv,.save⟩,⟨kinds scalarEnv,.call⟩,
    ⟨kinds scalarEnv,.restore⟩,⟨kinds scalarEnv,.ret⟩,⟨kinds scalarEnv,.load⟩]
  rows := #[0,1,2,3,4,1,5,4] }

/-- Includes all edge and observable-exit checks. The missing footprint guard
is still necessary: this finite type certificate alone is not a validator. -/
theorem alias_uses_checked : checkUsesFast aliasOld aliasNew aliasCert aliasUses = true := by decide +kernel

/-- The missing guard is logically necessary for every policy hiding the
saved slot. This is a kernel-checked rejection of the proposed shortcut. -/
theorem alias_guard_impossible (p : MemoryPolicy) (resume : Addr → Addr → Prop)
    (member : 4104 ∈ p.slots) :
    ¬ Guards p resume (.memory true .x 0 1 (.offset 0))
      (.memory true .x 0 1 (.offset 0)) .load (aliasInitial aliasOld) (aliasInitial aliasNew) := by
  intro guard
  have kept : p.keep 4104 := guard 0 (by decide)
  exact p.hidden 4104 member 4104 kept ⟨0, by decide, by decide⟩

/-- A load-only pool pointer still needs a range proof: a scalar index can
leave the suffix and read two different ordinary addresses after relocation. -/
def rangeOld : Array (BitVec 32) :=
  #[0x14000001, 0x10000080, 0x8b010000, 0x39400000, 0xd65f03c0, 0x12345678]
def rangeNew : Array (BitVec 32) :=
  #[0x10000080, 0x8b010000, 0x39400000, 0xd65f03c0, 0x12345678]
def rangeCert : Certificate := {
  oldCodeWords := 5, newCodeWords := 4, oldEntry := 0, newEntry := 0
  blocks := #[⟨0,1,0,.deleteJump⟩, ⟨1,4,0,.unchanged⟩]
  order := #[0,1], positions := #[0,1] }
def rangeInitial (words : Array (BitVec 32)) : Arm64.State :=
  {mem := fun a => if a = 276 then 12 else if a = 272 then 8 else Layout.Obstructions.memory words a,
    x := fun r => if r.val = 30 then 512 else if r.val = 1 then 256 else 0}

theorem range_checked : Layout.check rangeOld rangeNew rangeCert = true := by decide +kernel
theorem range_old_result : (run 5 (rangeInitial rangeOld)).map (fun s => (s.pc,s.x 0)) =
    some (512,12) := by decide +kernel
theorem range_new_result : (run 4 (rangeInitial rangeNew)).map (fun s => (s.pc,s.x 0)) =
    some (512,8) := by decide +kernel

theorem range_load_typechecks :
    checkRule #[] (set scalarEnv 0 .pool) (.memory true .b 0 0 (.offset 0))
      (.memory true .b 0 0 (.offset 0)) .poolLoad = true := by decide +kernel

theorem range_bound_impossible : ¬ (256+Size.b.bytes ≤ 4) := by decide +kernel

def rangeUses : UseCertificate := {
  slots := #[]
  templates := #[⟨kinds scalarEnv,.jump⟩,⟨kinds scalarEnv,.poolAdr⟩,
    ⟨kinds (set scalarEnv 0 .pool),.poolAdd⟩,⟨kinds (set scalarEnv 0 .pool),.poolLoad⟩,
    ⟨kinds scalarEnv,.ret⟩]
  rows := #[0,1,2,3,4] }

theorem range_uses_checked : checkUsesFast rangeOld rangeNew rangeCert rangeUses = true := by decide +kernel

def returnedPoolUses : UseCertificate := {
  slots := #[]
  templates := #[⟨kinds scalarEnv,.poolAdr⟩,⟨kinds (set scalarEnv 0 .pool),.jump⟩,
    ⟨kinds (set scalarEnv 0 .pool),.ret⟩,⟨kinds scalarEnv,.ret⟩]
  rows := #[0,1,2,3] }

theorem reject_pool_result :
    checkUsesFast Layout.Obstructions.adrOld Layout.Obstructions.adrNew Layout.Obstructions.adrCert
      returnedPoolUses = false := by decide +kernel

theorem reject_link_copy :
    checkRule #[] scalarEnv (.logical .x64 .orr false 0 31 (.shifted 30 .lsl 0))
      (.logical .x64 .orr false 0 31 (.shifted 30 .lsl 0)) .pure = false := by decide +kernel

theorem reject_pool_store :
    checkRule #[] (set scalarEnv 0 .pool) (.memory false .x 0 1 (.offset 0))
      (.memory false .x 0 1 (.offset 0)) .store = false := by decide +kernel

end Layout.AddressUse.Obstructions
