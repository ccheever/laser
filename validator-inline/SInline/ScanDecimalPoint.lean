import SInline.ScanDecimalNumber
import S4Shape.V2.ScanJoint.DecimalPoint

-- @ref LLP 0002.003#118-s4-the-route — retain the existing endpoint bounds and NumberSlice admission after the lifted numeric execution.
namespace SInline.ScanDecimalPoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2
open ScanProgress (Sync)
open ScanProgress.Decimal
open S4Shape.V2.ScanJoint.Identifier
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

structure Point (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry)
    (q : ScanDecimalEntry.Point o entry b) where
  frozen : Config
  actual : Config
  next : Nat
  exponent : Bool
  path : ScanRelation.PairedPath o q.frozen q.actual frozen actual
  frozenRead : CoreRules.ReadEffect numberKeep q.frozen.frame q.frozen.state frozen.state
  actualRead : CoreRules.ReadEffect numberKeep q.actual.frame q.actual.state actual.state
  invariant : ScanInvariant o.af frozen o.initial b.logical.current o.start o.finish next o.available
  frozenKnown : Inputs frozen (ScanDecimal.tokenEnv b.logical.cursor next o.finish o.initial.base)
  actualKnown : Inputs actual (ScanDecimal.tokenEnv b.logical.cursor next o.finish o.initial.base)
  frozenExponent : Inputs frozen [("exponent@2293",.bool exponent)]
  actualExponent : Inputs actual [("exponent@2293",.bool exponent)]
  advance : b.logical.cursor < next
  bound : next ≤ o.finish
  frozenTodo : frozen.todo = .stmt ScanDecimal.overflow :: .stmt ScanDecimal.kind :: commitRest false o b.logical
  actualTodo : actual.todo = .stmt overflow :: .stmt kind :: ScanNondash.commitRest o entry b
  number : exponent = true → NumberSlice o.af frozen.state.mem b.logical.cursor next

theorem point (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry)
    (q : ScanDecimalEntry.Point o entry b)
    (selected : ScanProgress.Decimal (byteAt o.af b.logical.frozen.state.mem b.logical.cursor)
      (byteAt o.af b.logical.frozen.state.mem (b.logical.cursor+1))) : Nonempty (Point o entry b q) := by
  obtain ⟨f,v,path,readF,readV,valuesF,valuesV,todoF,todoV⟩ := ScanDecimalNumber.run o entry b q
  have effectF := HomeExtension.effect
    (show CoreRules.ReadPath lexerS3 o.af numberKeep q.frozen f from
      ⟨path.frozen.count,path.frozen.steps,path.frozen.safe,path.frozen.immutable,path.frozen.frame,path.frozen.callers,readF⟩)
  let next := numericEnd o.af q.frozen.state.mem b.logical.cursor o.finish
  let flag := numericExponent o.af q.frozen.state.mem b.logical.cursor o.finish
  have digit : digitByte (byteAt o.af q.frozen.state.mem b.logical.cursor) = true := by
    have bound : b.logical.cursor < o.af.n+64 := by have := b.logical.inside; have := b.logical.sync.finish_bound; omega
    have bytes := (S4Shape.V2.ScanJoint.Identifier.checkpoint_source q.sync b.logical.cursor bound).trans
      (S4Shape.V2.ScanJoint.Identifier.checkpoint_source b.logical.sync b.logical.cursor bound).symm
    change digitByte (q.frozen.state.mem _).toNat = true
    rw [bytes]
    exact selected.2.2
  have whole := ScanDecimal.endpoint_spec o.af q.frozen.state.mem b.logical.cursor o.finish q.sync.cursor_bound
  have progress := ScanDecimal.endpoint_progress o.af q.frozen.state.mem b.logical.cursor o.finish b.logical.inside digit
  have fraction := ScanDecimal.fraction_bounds o.af q.frozen.state.mem _ o.finish whole.2.1
  have number := ScanDecimal.number_bounds o.af q.frozen.state.mem
    (numericMarker o.af q.frozen.state.mem b.logical.cursor o.finish) o.finish fraction.2
  have advance : b.logical.cursor < next := by
    dsimp [next,numericEnd,numericMarker] at *
    omega
  have upper : next ≤ o.finish := number.2
  have cursorRead : f.frame.read f.state "i@1393" = .ok (u64 next) :=
    valuesF ("i@1393",u64 next) (by simp [numberValues,next])
  have invariant := ScanDecimal.invariant_after_read q.sync.frozenInv path.frozen.frame readF
    (fun name member => List.mem_append_left _ member) (Nat.le_of_lt advance) upper cursorRead
  have knownF : Inputs f (ScanDecimal.tokenEnv b.logical.cursor next o.finish o.initial.base) := by
    intro nv member
    rcases List.mem_append.mp member with member | member
    · exact valuesF nv (by simpa only [ScanDecimal.numberEnv,numberValues,next,flag,List.cons_append,List.nil_append] using List.mem_append_left [("exponent@2293",.bool flag)] member)
    · rcases List.mem_singleton.mp member with rfl
      have base := ScanDecimal.invariant_bounds q.sync.frozenInv
      change f.frame.read f.state "bad_col@1360" = _
      rw [path.frozen.frame]
      have keeps : q.frozen.frame.read f.state "bad_col@1360" = q.frozen.frame.read q.frozen.state "bad_col@1360" :=
        readF.1.2.2.2.2.2 "bad_col@1360" (by simp [numberKeep,Scan.scanReadonly])
      rw [keeps]
      simpa only [base.2.2.2.2] using q.frozenReads ("bad_col@1360",u32 (b.logical.cursor-b.logical.current.base+1)) (by simp [S4Shape.V2.ScanJoint.Identifier.carry])
  have knownV : Inputs v (ScanDecimal.tokenEnv b.logical.cursor next o.finish o.initial.base) := by
    intro nv member
    rcases List.mem_append.mp member with member | member
    · exact valuesV nv (by simpa only [ScanDecimal.numberEnv,numberValues,next,flag,List.cons_append,List.nil_append] using List.mem_append_left [("exponent@2293",.bool flag)] member)
    · rcases List.mem_singleton.mp member with rfl
      have base := ScanDecimal.invariant_bounds q.sync.frozenInv
      change v.frame.read v.state "bad_col@1360" = _
      rw [path.variant.frame]
      have keeps : q.actual.frame.read v.state "bad_col@1360" = q.actual.frame.read q.actual.state "bad_col@1360" :=
        readV.1.2.2.2.2.2 "bad_col@1360" (by simp [numberKeep,Scan.scanReadonly])
      rw [keeps]
      simpa only [base.2.2.2.2] using q.actualReads ("bad_col@1360",u32 (b.logical.cursor-b.logical.current.base+1)) (by simp [S4Shape.V2.ScanJoint.Identifier.carry])
  refine ⟨⟨f,v,next,flag,path,readF,readV,invariant,knownF,knownV,
    (fun nv member => valuesF nv (by simpa only [numberValues,flag,next,List.cons_append,List.nil_append] using List.mem_append_right [("i@1393",u64 next),("begin@1610",u64 b.logical.cursor),("end@1289",u64 o.finish)] member)),
    (fun nv member => valuesV nv (by simpa only [numberValues,flag,next,List.cons_append,List.nil_append] using List.mem_append_right [("i@1393",u64 next),("begin@1610",u64 b.logical.cursor),("end@1289",u64 o.finish)] member)),
    advance,upper,todoF,todoV,?_⟩⟩
  intro accepted
  rw [readF.1.2.1]
  exact ScanDecimal.scanned_number_slice o.af q.frozen.state.mem b.logical.cursor o.finish b.logical.inside
    q.sync.finish_bound digit accepted

#print axioms point
end SInline.ScanDecimalPoint
