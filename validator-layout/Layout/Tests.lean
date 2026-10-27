import Layout.Obstructions

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] negative word tests supplement the open semantic proof.
namespace Layout.Tests
open Validator Arm64 Obstructions
set_option maxRecDepth 100000
set_option maxHeartbeats 0

theorem reject_pool_mutation :
    check adrOld (adrNew.set! 3 0) adrCert = false := by decide +kernel
theorem reject_wrong_branch :
    check (adrOld.set! 1 0x14000002) adrNew adrCert = false := by decide +kernel
theorem reject_missing_block :
    check adrOld adrNew {adrCert with order := #[0,1,1]} = false := by decide +kernel
theorem reject_bad_entry :
    check adrOld adrNew {adrCert with newEntry := 1} = false := by decide +kernel

def condOld : Array (BitVec 32) :=
  #[0x54000060,0xd2800020,0xd65f03c0,0xd2800040,0xd65f03c0]
def condNew : Array (BitVec 32) :=
  #[0x54000061,0xd2800040,0xd65f03c0,0xd2800020,0xd65f03c0]
def condCert : Certificate := {
  oldCodeWords := 5, newCodeWords := 5, oldEntry := 0, newEntry := 0
  blocks := #[⟨0,1,0,.complement⟩,⟨1,2,3,.unchanged⟩,⟨3,2,1,.unchanged⟩]
  order := #[0,2,1], positions := #[0,2,1] }

theorem complemented_checked : check condOld condNew condCert = true := by decide +kernel
theorem reject_al_nv :
    check (condOld.set! 0 0x5400006e) (condNew.set! 0 0x5400006f) condCert = false := by decide +kernel
theorem reject_wrong_complement :
    check condOld (condNew.set! 0 0x54000060) condCert = false := by decide +kernel

/-- Check all sixteen NZCV states through fetch/decode and normal return. -/
theorem complemented_results : ∀ n z c v : Bool,
    let old := {(initial condOld) with flags := ⟨n,z,c,v⟩}
    let new := {(initial condNew) with flags := ⟨n,z,c,v⟩}
    (run 3 old).map (fun s => (s.pc,s.x 0,s.flags)) =
      (run 3 new).map (fun s => (s.pc,s.x 0,s.flags)) := by decide +kernel

def insertOld : Array (BitVec 32) := #[0xb4000040,0xd65f03c0,0xd65f03c0]
def insertNew : Array (BitVec 32) := #[0xb4000040,0x14000002,0xd65f03c0,0xd65f03c0]
def insertCert : Certificate := {
  oldCodeWords := 3, newCodeWords := 4, oldEntry := 0, newEntry := 0
  blocks := #[⟨0,1,0,.insertJump⟩,⟨1,1,3,.unchanged⟩,⟨2,1,2,.unchanged⟩]
  order := #[0,2,1], positions := #[0,2,1] }

def nonzeroInitial (words : Array (BitVec 32)) : Arm64.State :=
  {(initial words) with x := fun r => if r = 30 then 256 else if r = 0 then 1 else 0}

theorem inserted_checked : check insertOld insertNew insertCert = true := by decide +kernel
theorem reject_insert_target :
    check insertOld (insertNew.set! 1 0x14000000) insertCert = false := by decide +kernel
theorem inserted_old_return :
    (run 2 (nonzeroInitial insertOld)).map (·.pc) = some 256 := by decide
theorem inserted_new_pending :
    (run 2 (nonzeroInitial insertNew)).map (·.pc) = some 12 := by decide
theorem inserted_new_return :
    (run 3 (nonzeroInitial insertNew)).map (·.pc) = some 256 := by decide
theorem inserted_taken_return :
    (run 2 (initial insertNew)).map (·.pc) = some 256 := by decide

end Layout.Tests
