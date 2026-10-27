import SInline.ScanDecimalPoint
import SInline.ScanReadEffects
import SInline.ScanCallResources
import S4Shape.V2.ScanJoint.DecimalCallPoint

-- @ref LLP 0002.003#118-s4-the-route — reuse the existing accepted-exponent prefix and stop at the actual unchanged number call in the enlarged frame.
namespace SInline.ScanDecimalCallPoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open S4Shape.V2
open ScanJoint
open ScanJoint.Decimal
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 def targetRest (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry) : List Task :=
   .stmt (overflowCopy true) :: .branch (overflowTest true) (.ret [.lit (u32 3)]) .skip ::
     .stmt (kind true) :: ScanNondash.commitRest o entry b

structure Point {o : ScanProgress.Origin} {entry : Config} {b : ScanBody.Point o entry}
    {q : ScanDecimalEntry.Point o entry b} (np : ScanDecimalPoint.Point o entry b q) where
  frozen : Config
  actual : Config
  path : ScanRelation.PairedPath o np.frozen np.actual frozen actual
  frozenLive : LiveFrame LaserFragment.fn_934 frozen
  actualLive : LiveFrame inlineScan actual
  invariant : ScanInvariant o.af frozen o.initial b.logical.current o.start o.finish np.next o.available
  frozenEffect : Effect LaserFragment.fn_934 q.frozen frozen (fun _ => False)
  actualEffect : Effect inlineScan q.actual actual (fun _ => False)
  frozenKnown : Inputs frozen (ScanDecimal.tokenEnv b.logical.cursor np.next o.finish o.initial.base)
  actualKnown : Inputs actual (ScanDecimal.tokenEnv b.logical.cursor np.next o.finish o.initial.base)
  frozenArgs : Inputs frozen [("$callArgument204",u64 b.logical.cursor),("$callArgument205",u64 np.next)]
  actualArgs : Inputs actual [("begin@1610",u64 b.logical.cursor),("i@1393",u64 np.next)]
  number : NumberSlice o.af frozen.state.mem b.logical.cursor np.next
  frozenTodo : frozen.todo = .stmt (overflowCall false) :: callRest false o b.logical
  actualTodo : actual.todo = .stmt (overflowCall true) :: targetRest o entry b

 theorem point (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry)
    (q : ScanDecimalEntry.Point o entry b) (np : ScanDecimalPoint.Point o entry b q) (accepted : np.exponent = true) :
    Nonempty (Point np) := by
   have names : ∀ name ∈ Scan.scanReadonly, name ∈ ScanProgress.Decimal.numberKeep := fun _ h => List.mem_append_left _ h
   have effectNPF := ScanReadEffects.frozen q.sync.frozenLive np.path.frozen np.frozenRead names
   have effectNPV := ScanReadEffects.actual q.live np.path.variant np.actualRead names
   have liveF := Split.live_after q.sync.frozenLive effectNPF
   have liveV := Split.live_after q.live effectNPV
   have inputF : Inputs np.frozen (overflowInput b.logical.cursor np.next) := by
     intro nv member
     simp only [overflowInput,List.mem_cons,List.not_mem_nil,or_false] at member
     rcases member with rfl | rfl | rfl
     · simpa only [accepted] using np.frozenExponent ("exponent@2293",.bool np.exponent) (by simp)
     all_goals exact np.frozenKnown _ (by simp [ScanDecimal.tokenEnv,ScanDecimal.numberEnv])
   have actualInput : Inputs np.actual (overflowInput b.logical.cursor np.next) := by
     intro nv member
     simp only [overflowInput,List.mem_cons,List.not_mem_nil,or_false] at member
     rcases member with rfl | rfl | rfl
     · simpa only [accepted] using np.actualExponent ("exponent@2293",.bool np.exponent) (by simp)
     all_goals exact np.actualKnown _ (by simp [ScanDecimal.tokenEnv,ScanDecimal.numberEnv])
   have inputV : Inputs (Projection.config shapeScan.locals.length np.actual) (overflowInput b.logical.cursor np.next) := by
     intro nv member
     have declared : nv.1 ∈ shapeScan.locals.map Local.name := by
       simp only [overflowInput,List.mem_cons,List.not_mem_nil,or_false] at member
       rcases member with rfl | rfl | rfl <;> (dsimp only; decide +kernel)
     exact (Projection.named_read shapeScan inlineScan np.actual scan_original_locals liveV.shape nv.1 declared).trans (actualInput nv member)
   obtain ⟨f,pf,lf,frameF,localF,agreeF,todoF⟩ := overflow_to_call false (p := lexerS3) (a := o.af)
     liveF inputF np.frozenTodo
   obtain ⟨old,pv,_,frameV,localV,agreeV,todoV⟩ := overflow_to_call true (p := shapeProgram) (a := o.av)
     (Projection.scan_live np.actual liveV) inputV np.actualTodo
   have oldRead : ReadPath shapeProgram o.av tailKeep (Projection.config shapeScan.locals.length np.actual) old :=
     ⟨pv.count,pv.steps,pv.safe,pv.immutable,pv.frame,pv.callers,ReadEffect.localUpdate localV⟩
   have lifted := ScanExtend.scoped_read_path liveV (readonly := tailKeep) (by decide +kernel) oldRead
   let v := ScanExtend.restore np.actual old
   have pathV := HomeExtension.path lifted
   have readV := HomeExtension.effect lifted
   have keep : ∀ name ∈ ScanProgress.Decimal.numberKeep, name ∈ tailKeep := by
     intro name member
     rcases List.mem_append.mp member with member | member
     · exact List.mem_append_left _ (List.mem_append_left _ member)
     · rcases List.mem_singleton.mp member with rfl; simp [tailKeep]
   have readF := np.frozenRead.trans (ReadEffect.localUpdate (by simpa only [np.path.frozen.frame] using localF.restrict keep))
   have readAllV := np.actualRead.trans (by
     simpa only [np.path.variant.frame] using ScanReadEffects.restrict readV keep)
   have fullF := np.path.frozen.trans pf
   have fullV := np.path.variant.trans pathV
   have effectF := ScanReadEffects.frozen q.sync.frozenLive fullF readF names
   have effectV := ScanReadEffects.actual q.live fullV readAllV names
   have invariant := Scan.invariant_of_local np.invariant frameF (localF.restrict (fun _ h => List.mem_append_left _ h))
   have knownF := ScanDecimal.preserved_inputs frameF (ReadEffect.localUpdate localF) np.frozenKnown ScanDecimal.token_stable_names
   have knownV := ScanDecimal.preserved_inputs pathV.frame readV np.actualKnown ScanDecimal.token_stable_names
   refine ⟨⟨f,v,⟨pf,pathV,HomeExtension.read_bytes readV⟩,lf,Split.live_after q.live effectV,
     invariant,effectF,effectV,knownF,knownV,?_,?_,?_,todoF,todoV⟩⟩
   · intro nv member
     simp only [List.mem_cons,List.not_mem_nil,or_false] at member
     rcases member with rfl | rfl <;> exact agreeF _ _ rfl
   · intro nv member
     have declared : nv.1 ∈ shapeScan.locals.map Local.name := by
       simp only [List.mem_cons,List.not_mem_nil,or_false] at member
       rcases member with rfl | rfl <;> (dsimp only; decide +kernel)
     apply (ScanExtend.read liveV declared frameV).trans
     simp only [List.mem_cons,List.not_mem_nil,or_false] at member
     rcases member with rfl | rfl <;> exact agreeV _ _ rfl
   · rw [localF.2.1]
     exact np.number accepted

#print axioms point
end SInline.ScanDecimalCallPoint
