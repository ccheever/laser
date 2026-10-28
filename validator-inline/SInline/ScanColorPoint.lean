import SInline.ScanColorCounter
import SInline.ScanReadEffects
import SInline.ScanCallResources
import S4Shape.V2.ScanJoint.ColorAcceptPoint

-- @ref LLP 0002.003#118-s4-the-route — lift the reused color hex/count prefix once and retain real inline helper resources before acceptance.
namespace SInline.ScanColorPoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2
open ScanJoint
open ScanJoint.Quoted
open ScanJoint.Quoted.Color
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

structure Point {o : ScanProgress.Origin} {entry : Config} {b : ScanBody.Point o entry} {startF startV : Config}
    (q : ScanQuotedEntry.Point o entry b startF startV .color (arm false .color) (arm true .color)) where
  frozen : Config
  actual : Config
  next : Nat
  path : ScanRelation.PairedPath o q.frozen q.actual frozen actual
  invariant : ScanInvariant o.af frozen o.initial b.logical.current o.start o.finish next o.available
  frozenEffect : Effect LaserFragment.fn_934 q.frozen frozen (fun _ => False)
  actualEffect : Effect inlineScan q.actual actual (fun _ => False)
  frozenKnown : Inputs frozen (coordinates b.logical.cursor next o.finish o.initial.base)
  actualKnown : Inputs actual (coordinates b.logical.cursor next o.finish o.initial.base)
  frozenInput : Inputs frozen (countOut false b.logical.cursor next o.finish (next-b.logical.cursor-1))
  actualInput : Inputs actual (countOut true b.logical.cursor next o.finish (next-b.logical.cursor-1))
  source : Ident.Primitive.VSource o.av actual
  distinctBuffers : distinct (actual.frame.buffers.map (·.name)) = true
  lower : b.logical.cursor < next
  upper : next ≤ o.finish
  frozenTodo : frozen.todo = .stmt (refuse false) :: .stmt (kindCode false) :: Identifier.commitRest false o b.logical
  actualTodo : actual.todo = .stmt (refuse true) :: .stmt (kindCode true) :: ScanNondash.commitRest o entry b

 def Point.count {o : ScanProgress.Origin} {entry : Config} {b : ScanBody.Point o entry}
    {q : ScanQuotedEntry.Point o entry b startF startV .color (arm false .color) (arm true .color)}
    (cp : Point q) := cp.next-b.logical.cursor-1

 theorem run (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry)
    (q : ScanQuotedEntry.Point o entry b startF startV .color (arm false .color) (arm true .color)) : Nonempty (Point q) := by
   obtain ⟨pp⟩ := ScanColorPost.run o entry b q
   obtain ⟨cp⟩ := ScanColorCounter.run o entry b q pp
   obtain ⟨path,readV⟩ := ScanQuotedFacts.lift q.live (readonly := keep) (by decide +kernel) cp.path cp.variantRead
   let v := ScanExtend.restore q.actual cp.variant
   have effectV := ScanReadEffects.actual q.live path.variant readV (fun _ h => List.mem_append_left _ h)
   obtain ⟨frameF,frameV,memory,contract,pools⟩ := ScanCallResources.after_read q.sync cp.frozenEffect effectV
   have knownV := ScanQuotedFacts.inputs q.live cp.path.variant.frame
     (values := coordinates b.logical.cursor pp.next o.finish o.initial.base)
     (by intro nv member; simp only [coordinates,List.mem_cons,List.not_mem_nil,or_false] at member
         rcases member with rfl | rfl | rfl | rfl <;> (dsimp only; decide +kernel)) cp.variantKnown
   have inputsV := ScanQuotedFacts.inputs q.live cp.path.variant.frame
     (values := countOut true b.logical.cursor pp.next o.finish (pp.next-b.logical.cursor-1))
     (by intro nv member; simp only [countOut,countInitOut,countInput,ScanSplit.Quoted.colorCaptureInput,
           Bool.true_eq,ite_true,List.mem_cons,List.not_mem_nil,or_false] at member
         rcases member with rfl | rfl | rfl | rfl <;> (dsimp only; decide +kernel))
     (count_inputs true _ _ _ _ cp.variantAgrees)
   have source : Ident.Primitive.VSource o.av v := by
     refine ⟨contract,?_,?_⟩
     · rw [effectV.1]
       exact q.sync.variant_source
     · rw [readV.1.2.2.1]
       exact q.sync.source_initialized
   have buffers : distinct (v.frame.buffers.map (·.name)) = true := by
     rw [frameV]
     exact o.entries.variantBufferDistinct
   exact ⟨⟨cp.frozen,v,pp.next,path,cp.invariant,cp.frozenEffect,effectV,
     cp.frozenKnown,knownV,count_inputs false _ _ _ _ cp.frozenAgrees,inputsV,source,buffers,
     pp.lower,pp.upper,cp.frozenTodo,cp.variantTodo⟩⟩

#print axioms run
end SInline.ScanColorPoint
