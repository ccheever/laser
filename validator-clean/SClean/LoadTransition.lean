import SClean.HeapEntry

/-!
[inferred] A successful actual IR load commutes with pool relocation. Its
address check and loaded value come from the proved access adapter, and its
cell write comes from the existing frame-write transport theorem.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close a real memory statement in the relocated IR replay.
-/
namespace SClean.LoadTransition
open Validator Showcase.FragmentV1 Lower.FragmentV1 PoolExpressions PoolFrames
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def event (move : Addr → Addr) (b : Buffer) (field : Field) (address : Addr) (site : Site) : Access :=
  ⟨b.region,b.role,false,AccessRelocation.moveAddress move b address,field.ty.bytes,site⟩

theorem source (p : Program) (c : Config) (destination name fieldName : Name) (index : Expr) (check : Check)
    (b : Buffer) (field : Field) (address : Addr) (written : State)
    (accessed : accessAddress p c.frame c.state name index fieldName false = .ok (b,field,address,true))
    (write : c.frame.write c.state destination (field.ty.read c.state.mem address) = .ok written) :
    performStmt p c (.load destination name index fieldName check) =
      .ok (.next {c with state := recordAccess written b field address false check.site}) := by
  simp only [performStmt,accessed,Bind.bind,Except.bind,Bool.not_true,Bool.false_eq_true,↓reduceIte,write,Pure.pure,Except.pure]

theorem target (move : Addr → Addr) (p : Program) (a : EntryInput) (originalMemory : Mem) (contract : InputContract p a originalMemory)
    (c : Config) (memory : Mem) (initialized : Addr → Bool) (accesses : List Access)
    (facts : LocalAccess.Facts move p a c.frame c.state (heap c.state memory initialized accesses))
    (destination name fieldName : Name) (index : Expr) (check : Check)
    (b : Buffer) (field : Field) (address : Addr) (written : State)
    (accessed : accessAddress p c.frame c.state name index fieldName false = .ok (b,field,address,true))
    (write : c.frame.write c.state destination (field.ty.read c.state.mem address) = .ok written) :
    performStmt p (PoolConfig.config move memory initialized accesses c) (.load destination name index fieldName check) =
      .ok (.next (PoolConfig.config move memory initialized (event move b field address check.site :: accesses)
        {c with state := recordAccess written b field address false check.site})) := by
  have targetAccess := LocalAccess.access move p a c.frame c.state (heap c.state memory initialized accesses) facts name fieldName index false
  rw [accessed] at targetAccess
  dsimp only [Except.map,AccessRelocation.result] at targetAccess
  have bytes := LocalAccess.read move p a originalMemory contract c.frame c.state (heap c.state memory initialized accesses) facts
    name fieldName index b field address check.site accessed
  have targetWrite : (frame move c.frame).write (heap c.state memory initialized accesses) destination
      (field.ty.read (heap c.state memory initialized accesses).mem (AccessRelocation.moveAddress move b address)) = .ok (heap written memory initialized accesses) := by
    rw [←bytes,PoolFrames.write,write]
    rfl
  simp only [performStmt,PoolConfig.config,targetAccess,Bind.bind,Except.bind,Bool.not_true,Bool.false_eq_true,↓reduceIte,targetWrite,Pure.pure,Except.pure]
  rfl

#print axioms source
#print axioms target
end SClean.LoadTransition
