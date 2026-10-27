import SInline.ScanStringLoop
import SInline.ScanReadEffects

-- @ref LLP 0002.003#118-s4-the-route — lift the reused string setup and joint loop as one actual inline path, retaining exact reads, coordinates and local refusal exits.
namespace SInline.ScanStringInterior
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2
open ScanJoint
open ScanJoint.Quoted
open ScanJoint.Quoted.StringLiteral
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

structure Point {o : ScanProgress.Origin} {entry : Config} {b : ScanBody.Point o entry}
    {startF startV : Config}
    (q : ScanQuotedEntry.Point o entry b startF startV .stringLiteral (arm false .stringLiteral) (arm true .stringLiteral)) where
  frozen : Config
  actual : Config
  next : Nat
  path : ScanRelation.PairedPath o q.frozen q.actual frozen actual
  frozenRead : ReadEffect Color.keep q.frozen.frame q.frozen.state frozen.state
  actualRead : ReadEffect Color.keep q.actual.frame q.actual.state actual.state
  frozenKnown : Inputs frozen (Color.coordinates b.logical.cursor next o.finish o.initial.base)
  actualKnown : Inputs actual (Color.coordinates b.logical.cursor next o.finish o.initial.base)
  lower : b.logical.cursor+1 ≤ next
  upper : next ≤ o.finish
  stopped : Stopped (.stmt (after false) :: Identifier.commitRest false o b.logical)
    (.stmt (after true) :: ScanNondash.commitRest o entry b) frozen actual

 theorem run (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry)
    (q : ScanQuotedEntry.Point o entry b startF startV .stringLiteral (arm false .stringLiteral) (arm true .stringLiteral)) :
    Nonempty (Point q) := by
   obtain ⟨sp⟩ := ScanStringSetup.setup o entry b q
   obtain ⟨f,old,next,loopPath,facts,lower,upper,loopReadF,loopReadV,stopped⟩ := ScanStringLoop.run o entry b q sp
   have path := sp.path.trans loopPath
   have readF := sp.frozenRead.trans (by simpa only [sp.path.frozen.frame] using loopReadF)
   have readOld := sp.variantRead.trans (by simpa only [sp.path.variant.frame] using loopReadV)
   obtain ⟨paired,readV⟩ := ScanQuotedFacts.lift q.live (readonly := Color.keep) (by decide +kernel) path readOld
   let v := ScanExtend.restore q.actual old
   have cursorF : f.frame.read f.state "i@1393" = .ok (u64 next) := facts.frozen.inputs ("i@1393",u64 next) (by simp [ScanSplit.Quoted.colorEnv])
   have cursorV : v.frame.read v.state "i@1393" = .ok (u64 next) :=
     (ScanExtend.read q.live (by decide +kernel) path.variant.frame).trans (facts.variant.inputs ("i@1393",u64 next) (by simp [ScanProgress.Decimal.env]))
   have base : b.logical.current.base = o.initial.base := q.sync.frozenInv.2.2.2.2.2.2.2.2.2.1
   have carryF := q.frozenReads
   have carryV := q.actualReads
   rw [base] at carryF carryV
   have knownF := ScanReadEffects.coordinates carryF paired.frozen.frame readF cursorF
   have knownV := ScanReadEffects.coordinates carryV paired.variant.frame readV cursorV
   refine ⟨⟨f,v,next,paired,readF,readV,knownF,knownV,lower,upper,?_⟩⟩
   rcases stopped with ⟨restF,restV,todoF,todoV⟩ | ⟨closed,closedF,closedV,todoF,todoV⟩
   · exact Or.inl ⟨restF,restV,todoF,todoV⟩
   · exact Or.inr ⟨closed,closedF,
       (ScanExtend.read q.live (by decide +kernel) path.variant.frame).trans closedV,todoF,todoV⟩

#print axioms run
end SInline.ScanStringInterior
