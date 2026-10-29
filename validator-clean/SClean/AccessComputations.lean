import SClean.PoolCallPreparation
import S4Homes.Recipe.Data.Access

/-!
[inferred] Reuse the existing successful-access decomposition, then retain the
layout-validity and full computed guard needed to replay that same access.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — transport actual IR address checks instead of assuming descriptors authorize an access.
-/
namespace SClean.AccessComputations
open Validator Showcase.FragmentV1 Lower.FragmentV1 PoolExpressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def address (buffer : Buffer) (layout : Layout) (field : Field) (index : Nat) : Addr :=
  BitVec.ofNat 64 (buffer.base.toNat+index*layout.stride+field.offset)

def checked (buffer : Buffer) (layout : Layout) (field : Field) (index : Nat) (s : State) (write : Bool) : Bool :=
  index < buffer.length && buffer.base.toNat+buffer.length*layout.stride ≤ 2^64 &&
    buffer.base.toNat%layout.alignment == 0 && buffer.base.toNat+index*layout.stride+field.offset+field.ty.bytes ≤ 2^64 &&
    (if write then buffer.writable && buffer.role != .source && buffer.role != .constant
      else initializedRange s (address buffer layout field index) field.ty.bytes)

theorem replay (p : Program) (f : Frame) (s : State) (name fieldName : Name) (index : Expr) (write : Bool)
    (buffer : Buffer) (layout : Layout) (field : Field) (width : Width) (bits : BitVec width.bits)
    (found : f.buffer name = .ok buffer) (layoutFound : p.layout buffer.layout = .ok layout)
    (valid : layout.valid = true) (fieldFound : layout.fields.find? (·.name == fieldName) = some field)
    (evaluated : eval f s index = .ok (.bits width bits)) :
    accessAddress p f s name index fieldName write =
      .ok (buffer,field,address buffer layout field bits.toNat,checked buffer layout field bits.toNat s write) := by
  simp only [accessAddress,found,layoutFound,valid,fieldFound,evaluated,Bool.not_true,Bool.false_eq_true,↓reduceIte,
    Bind.bind,Except.bind,Option.toExcept,Pure.pure,Except.pure,Value.asNat,address,checked]

theorem parts (p : Program) (f : Frame) (s : State) (name fieldName : Name) (index : Expr) (write : Bool)
    (buffer : Buffer) (field : Field) (addr : Addr)
    (access : accessAddress p f s name index fieldName write = .ok (buffer,field,addr,true)) :
    ∃ (layout : Layout) (width : Width) (bits : BitVec width.bits), f.buffer name = .ok buffer ∧ p.layout buffer.layout = .ok layout ∧
      layout.valid = true ∧ layout.fields.find? (·.name == fieldName) = some field ∧
      eval f s index = .ok (.bits width bits) ∧ addr = address buffer layout field bits.toNat ∧
      checked buffer layout field bits.toNat s write = true := by
  let ir : Config := ⟨s,f,[],[]⟩
  obtain ⟨layout,width,bits,found,layoutFound,fieldFound,evaluated,addrEq⟩ :=
    S4Homes.Recipe.Data.access_source (ir := ir) access
  dsimp only [ir] at found evaluated
  have valid : layout.valid = true := by
    cases valid : layout.valid with
    | true => rfl
    | false => simp only [accessAddress,found,layoutFound,valid,Bool.not_false,↓reduceIte,Bind.bind,Except.bind] at access; contradiction
  have actual := replay p f s name fieldName index write buffer layout field width bits found layoutFound valid fieldFound evaluated
  have equal := Except.ok.inj (actual.symm.trans access)
  exact ⟨layout,width,bits,found,layoutFound,valid,fieldFound,evaluated,addrEq,congrArg (fun result => result.2.2.2) equal⟩

theorem nonconstant (move : Addr → Addr) (b : Buffer) (role : b.role ≠ .constant) : PoolExpressions.buffer move b = b := by
  unfold PoolExpressions.buffer
  rw [if_neg role]

theorem «public» (move : Addr → Addr) (p : Program) (f : Frame) (s t : State)
    (cells : s.cells = t.cells) (name fieldName : Name) (index : Expr) (write : Bool)
    (buffer : Buffer) (field : Field) (addr : Addr) (role : buffer.role ≠ .constant)
    (access : accessAddress p f s name index fieldName write = .ok (buffer,field,addr,true))
    (initialized : initializedRange s addr field.ty.bytes = initializedRange t addr field.ty.bytes) :
    accessAddress p (frame move f) t name index fieldName write = .ok (buffer,field,addr,true) := by
  obtain ⟨layout,width,bits,found,layoutFound,valid,fieldFound,evaluated,addrEq,accepted⟩ :=
    parts p f s name fieldName index write buffer field addr access
  have moved : (frame move f).buffer name = .ok buffer := by
    rw [PoolExpressions.lookup,found]
    change (Except.ok (PoolExpressions.buffer move buffer) : EvalM Buffer) = .ok buffer
    rw [nonconstant move buffer role]
  have targetEval := (PoolExpressions.expression move f s t cells index).trans evaluated
  have targetCheck : checked buffer layout field bits.toNat t write = true := by
    unfold checked at accepted ⊢
    rw [addrEq] at initialized
    rw [←initialized]
    exact accepted
  rw [replay p (frame move f) t name fieldName index write buffer layout field width bits moved layoutFound valid fieldFound targetEval,
    targetCheck,←addrEq]

#print axioms parts
#print axioms «public»
end SClean.AccessComputations
