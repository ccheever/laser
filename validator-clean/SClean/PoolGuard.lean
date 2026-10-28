import SClean.PublicGuard
import SClean.PoolAccess

/-!
[inferred] The canonical byte pool is immutable and initialized throughout.
Its complete guard, including a false out-of-bounds result, depends only on
the index and length once placement supplies the nonwrapping extent.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — relocate negative as well as positive constant-pool checks.
-/
namespace SClean.PoolGuard
open Validator Showcase.FragmentV1 Lower.FragmentV1 AccessComputations PoolAccess
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem checked (b : Buffer) (state : State) (index : Nat) (write : Bool)
    (role : b.role = .constant) (length : b.length = 309) (nowrap : b.base.toNat+309 ≤ 2^64)
    (initialized : ∀ i, i < 309 → initializedRange state (b.base+BitVec.ofNat 64 i) 1 = true) :
    AccessComputations.checked b sourceLayout byteField index state write = (decide (index < 309) && !write) := by
  unfold AccessComputations.checked
  rw [length]
  by_cases bound : index < 309
  · have endBound : b.base.toNat+index+1 ≤ 2^64 := by omega
    have init := initialized index bound
    rw [address_byte]
    cases write <;> simp [sourceLayout,byteField,Ty.bytes,Width.bits,role,bound,nowrap,endBound,init,Nat.mod_one,show (BufferRole.constant != BufferRole.constant) = false from rfl,show (BufferRole.constant != BufferRole.source) = true from rfl]
  · simp [bound]

theorem equal (left right : Buffer) (source target : State) (index : Nat) (write : Bool)
    (leftRole : left.role = .constant) (rightRole : right.role = .constant)
    (leftLength : left.length = 309) (rightLength : right.length = 309)
    (leftNoWrap : left.base.toNat+309 ≤ 2^64) (rightNoWrap : right.base.toNat+309 ≤ 2^64)
    (leftInit : ∀ i, i < 309 → initializedRange source (left.base+BitVec.ofNat 64 i) 1 = true)
    (rightInit : ∀ i, i < 309 → initializedRange target (right.base+BitVec.ofNat 64 i) 1 = true) :
    AccessComputations.checked left sourceLayout byteField index source write =
      AccessComputations.checked right sourceLayout byteField index target write := by
  rw [checked left source index write leftRole leftLength leftNoWrap leftInit,
    checked right target index write rightRole rightLength rightNoWrap rightInit]

#print axioms checked
#print axioms equal
end SClean.PoolGuard
