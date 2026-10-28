import SClean.StoreRegions

/-!
[inferred] Transport the complete access computation, including lookup/type
errors and failed guards. Guard equivalence is supplied by the proved public
and canonical-pool rules; it is not a producer assertion.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — keep actual access-check behavior when moving constant descriptors.
-/
namespace SClean.AccessRelocation
open Validator Showcase.FragmentV1 Lower.FragmentV1 AccessComputations PoolExpressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

@[simp] theorem failure {α : Type} (message : String) : (throw message : EvalM α) = .error message := rfl

def moveAddress (move : Addr → Addr) (b : Buffer) (addr : Addr) : Addr :=
  if b.role = .constant then move b.base+(addr-b.base) else addr

theorem constant_address (move : Addr → Addr) (b : Buffer) (offset : Addr) (role : b.role = .constant) :
    moveAddress move b (b.base+offset) = move b.base+offset := by
  unfold moveAddress
  rw [if_pos role]
  bv_omega

def result (move : Addr → Addr) (r : Buffer × Field × Addr × Bool) : Buffer × Field × Addr × Bool :=
  (buffer move r.1,r.2.1,moveAddress move r.1 r.2.2.1,r.2.2.2)

theorem buffer_layout (move : Addr → Addr) (b : Buffer) : (buffer move b).layout = b.layout := by rfl

theorem address (move : Addr → Addr) (b : Buffer) (layout : Layout) (field : Field) (index : Nat) :
    AccessComputations.address (buffer move b) layout field index = moveAddress move b (AccessComputations.address b layout field index) := by
  by_cases role : b.role = .constant
  · simp [AccessComputations.address,buffer,moveAddress,role,BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq] <;> bv_omega
  · simp [AccessComputations.address,buffer,moveAddress,role]

theorem access (move : Addr → Addr) (p : Program) (f : Frame) (source target : State)
    (cells : source.cells = target.cells) (name fieldName : Name) (index : Expr) (write : Bool)
    (guards : ∀ b, f.buffer name = .ok b → ∀ layout, p.layout b.layout = .ok layout → layout.valid = true →
      ∀ field, layout.fields.find? (·.name == fieldName) = some field → ∀ i,
      checked b layout field i source write = checked (buffer move b) layout field i target write) :
    accessAddress p (frame move f) target name index fieldName write =
      (accessAddress p f source name index fieldName write).map (result move) := by
  cases found : f.buffer name with
  | error message => simp [accessAddress,PoolExpressions.lookup,found,Except.map,Bind.bind,Except.bind,Pure.pure,Except.pure,Functor.map,Bind.bind,Except.bind,Pure.pure,Except.pure,Functor.map]
  | ok b =>
    have moved : (frame move f).buffer name = .ok (buffer move b) := by rw [PoolExpressions.lookup,found]; rfl
    cases layoutEq : p.layout b.layout with
    | error message => simp [accessAddress,found,moved,buffer_layout,layoutEq,Except.map,Bind.bind,Except.bind,Pure.pure,Except.pure,Functor.map,Bind.bind,Except.bind,Pure.pure,Except.pure,Functor.map]
    | ok layout =>
      cases valid : layout.valid with
      | false => simp [accessAddress,found,moved,buffer_layout,layoutEq,valid,Except.map,Bind.bind,Except.bind,Pure.pure,Except.pure,Functor.map,Bind.bind,Except.bind,Pure.pure,Except.pure,Functor.map]
      | true =>
        cases fieldEq : layout.fields.find? (·.name == fieldName) with
        | none => simp [accessAddress,found,moved,buffer_layout,layoutEq,valid,fieldEq,Except.map,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Functor.map]
        | some field =>
          have evalEq := PoolExpressions.expression move f source target cells index
          cases evaluated : eval f source index with
          | error message => simp [accessAddress,found,moved,buffer_layout,layoutEq,valid,fieldEq,evalEq,evaluated,Except.map,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Functor.map]
          | ok value =>
            cases numeric : value.asNat with
            | error message => simp [accessAddress,found,moved,buffer_layout,layoutEq,valid,fieldEq,evalEq,evaluated,numeric,Except.map,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Functor.map]
            | ok i =>
              have guardEq := guards b found layout layoutEq valid field fieldEq i
              simp only [accessAddress,found,moved,buffer_layout,layoutEq,valid,fieldEq,evalEq,evaluated,numeric,
                Bool.not_true,Bool.false_eq_true,↓reduceIte,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
                Except.map]
              apply congrArg Except.ok
              change (buffer move b,field,AccessComputations.address (buffer move b) layout field i,checked (buffer move b) layout field i target write) =
                result move (b,field,AccessComputations.address b layout field i,checked b layout field i source write)
              rw [address,←guardEq]
              rfl

#print axioms address
#print axioms access
end SClean.AccessRelocation
