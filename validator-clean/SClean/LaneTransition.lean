import SClean.LanePermission
import SClean.StoreTransition

/-!
[inferred] Actual lane loads/stores transport the same sixteen checked bytes.
Successful stores remain ordinary-region writes; a constant role cannot pass
its write permission check.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close lane memory constructors in pool-relocated IR replay.
-/
namespace SClean.LaneTransition
open Validator Showcase.FragmentV1 Lower.FragmentV1 PoolExpressions PoolFrames
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def laneField : Field := ⟨"$lane",0,.lane128⟩

theorem load_target (move : Addr → Addr) (p : Program) (a : EntryInput)
    (c : Config) (memory : Mem) (initialized : Addr → Bool) (accesses : List Access)
    (facts : LocalAccess.Facts move p a c.frame c.state (heap c.state memory initialized accesses))
    (destination name : Name) (offset : Expr) (check : Check) (b : Buffer) (address : Addr) (written : State)
    (accessed : laneAddress p c.frame c.state name offset false = .ok (b,address,true))
    (write : c.frame.write c.state destination (.lane128 (c.state.mem.readLE address 16)) = .ok written) :
    performStmt p (PoolConfig.config move memory initialized accesses c) (.loadLane destination name offset check) =
      .ok (.next (PoolConfig.config move memory initialized (LoadTransition.event move b laneField address check.site :: accesses)
        {c with state := recordAccess written b laneField address false check.site})) := by
  have targetAccess := LaneAccess.access move p a c.frame c.state (heap c.state memory initialized accesses) facts name offset false
  rw [accessed] at targetAccess
  dsimp only [Except.map,LaneAccess.result] at targetAccess
  have bytes := LaneAccess.read move p a c.frame c.state (heap c.state memory initialized accesses) facts name offset b address accessed
  have targetWrite : (frame move c.frame).write (heap c.state memory initialized accesses) destination
      (.lane128 ((heap c.state memory initialized accesses).mem.readLE (AccessRelocation.moveAddress move b address) 16)) =
      .ok (heap written memory initialized accesses) := by
    rw [←bytes,PoolFrames.write,write]
    rfl
  simp only [performStmt,PoolConfig.config,targetAccess,Bind.bind,Except.bind,Bool.not_true,Bool.false_eq_true,↓reduceIte,targetWrite,Pure.pure,Except.pure]
  rfl

theorem store_target (move : Addr → Addr) (p : Program) (a : EntryInput) (originalMemory : Mem) (contract : InputContract p a originalMemory)
    (c : Config) (memory : Mem) (init : Addr → Bool) (accesses : List Access)
    (facts : LocalAccess.Facts move p a c.frame c.state (heap c.state memory init accesses))
    (name : Name) (offset expr : Expr) (check : Check) (b : Buffer) (address : Addr) (value : Value)
    (accessed : laneAddress p c.frame c.state name offset true = .ok (b,address,true))
    (evaluated : eval c.frame c.state expr = .ok value) (typed : Ty.lane128.accepts value = true) :
    performStmt p (PoolConfig.config move memory init accesses c) (.storeLane name offset expr check) =
      .ok (.next (PoolConfig.config move (value.write memory address) (StoreTransition.initialized init address 16)
        (StoreTransition.event b laneField address check.site :: accesses)
        {c with state := Hoare.storedState c.state b laneField address value check.site})) := by
  obtain ⟨layout,index,found,layoutFound,valid,addressEq,accepted⟩ := LaneAccess.parts p c.frame c.state name offset true b address accessed
  have member := BufferDescriptors.buffer_member c.frame name b found
  obtain ⟨region,regionMember,regionName,regionRole,nowrap,lower,upper,permission⟩ :=
    LanePermission.allowed p a originalMemory contract c.frame c.state name offset true b address check.site (facts.geometry b member) accessed
  have role : b.role ≠ .constant := by
    change region.role = b.role at regionRole
    rw [←regionRole]
    exact permission.2.2
  have targetAccess := LaneAccess.access move p a c.frame c.state (heap c.state memory init accesses) facts name offset true
  rw [accessed] at targetAccess
  simp only [Except.map,LaneAccess.result,AccessComputations.nonconstant move b role,AccessRelocation.moveAddress,role,↓reduceIte] at targetAccess
  have targetEval := PoolExpressions.expression move c.frame c.state (heap c.state memory init accesses) facts.cells expr
  rw [evaluated] at targetEval
  simp only [performStmt,PoolConfig.config,targetAccess,Bind.bind,Except.bind,Bool.not_true,Bool.false_eq_true,↓reduceIte,targetEval,typed,Pure.pure,Except.pure]
  rfl

#print axioms load_target
#print axioms store_target
end SClean.LaneTransition
