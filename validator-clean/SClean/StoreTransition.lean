import SClean.LoadTransition

/-!
[inferred] A successful typed IR store is never a constant-pool write. Its
unchanged descriptor/address and transported scalar expression therefore
produce a common store, preserving public byte equality and initialization.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close the actual common-store case of relocated IR replay.
-/
namespace SClean.StoreTransition
open Validator Showcase.FragmentV1 Lower.FragmentV1 PoolExpressions PoolFrames
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def initialized (old : Addr → Bool) (address : Addr) (bytes : Nat) : Addr → Bool := fun x =>
  (address.toNat ≤ x.toNat && x.toNat < address.toNat+bytes) || old x

def event (b : Buffer) (field : Field) (address : Addr) (site : Site) : Access :=
  ⟨b.region,b.role,true,address,field.ty.bytes,site⟩

theorem source (p : Program) (c : Config) (name fieldName : Name) (index expr : Expr) (check : Check)
    (b : Buffer) (field : Field) (address : Addr) (value : Value)
    (accessed : accessAddress p c.frame c.state name index fieldName true = .ok (b,field,address,true))
    (evaluated : eval c.frame c.state expr = .ok value) (typed : field.ty.accepts value = true) :
    performStmt p c (.store name index fieldName expr check) =
      .ok (.next {c with state := Hoare.storedState c.state b field address value check.site}) := by
  simp only [performStmt,accessed,Bind.bind,Except.bind,Bool.not_true,Bool.false_eq_true,↓reduceIte,evaluated,typed,Pure.pure,Except.pure]
  rfl

theorem target (move : Addr → Addr) (p : Program) (a : EntryInput) (originalMemory : Mem) (contract : InputContract p a originalMemory)
    (c : Config) (memory : Mem) (init : Addr → Bool) (accesses : List Access)
    (facts : LocalAccess.Facts move p a c.frame c.state (heap c.state memory init accesses))
    (name fieldName : Name) (index expr : Expr) (check : Check)
    (b : Buffer) (field : Field) (address : Addr) (value : Value)
    (accessed : accessAddress p c.frame c.state name index fieldName true = .ok (b,field,address,true))
    (evaluated : eval c.frame c.state expr = .ok value) (typed : field.ty.accepts value = true) :
    performStmt p (PoolConfig.config move memory init accesses c) (.store name index fieldName expr check) =
      .ok (.next (PoolConfig.config move (value.write memory address) (initialized init address field.ty.bytes)
        (event b field address check.site :: accesses)
        {c with state := Hoare.storedState c.state b field address value check.site})) := by
  obtain ⟨layout,width,bits,found,layoutFound,valid,fieldFound,indexValue,addressEq,accepted⟩ :=
    AccessComputations.parts p c.frame c.state name fieldName index true b field address accessed
  have member := BufferDescriptors.buffer_member c.frame name b found
  obtain ⟨region,regionMember,regionName,regionRole,nowrap,lower,upper,permission⟩ :=
    GuardPermission.allowed p a originalMemory contract c.frame c.state name fieldName index true b field address check.site
      (facts.geometry b member) accessed
  have role : b.role ≠ .constant := by
    change region.role = b.role at regionRole
    rw [←regionRole]
    exact permission.2.2
  have targetAccess := LocalAccess.access move p a c.frame c.state (heap c.state memory init accesses) facts name fieldName index true
  rw [accessed] at targetAccess
  simp only [Except.map,AccessRelocation.result,AccessComputations.nonconstant move b role,AccessRelocation.moveAddress,role,↓reduceIte] at targetAccess
  have targetEval := PoolExpressions.expression move c.frame c.state (heap c.state memory init accesses) facts.cells expr
  rw [evaluated] at targetEval
  simp only [performStmt,PoolConfig.config,targetAccess,Bind.bind,Except.bind,Bool.not_true,Bool.false_eq_true,↓reduceIte,targetEval,typed,Pure.pure,Except.pure]
  rfl

#print axioms source
#print axioms target
end SClean.StoreTransition
