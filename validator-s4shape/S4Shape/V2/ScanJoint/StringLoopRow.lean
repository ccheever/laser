import S4Shape.V2.ScanJoint.StringSetup
import S4Shape.V2.ScanJoint.KindJoin

-- @ref LLP 0002.003#115-for-ccheever — expose only the actual string while-loop as a named remaining replay row.
namespace S4Shape.V2.ScanJoint.Quoted.StringLiteral
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress (BodyPoint LoadedPoint)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

structure LoopPoint {o : ScanProgress.Origin} {b : BodyPoint o} {r : LoadedPoint o b}
    {q : Point o b r .stringLiteral (arm false .stringLiteral) (arm true .stringLiteral)} (sp : SetupPoint q) where
  frozen : Config
  variant : Config
  next : Nat
  path : PairedPath o sp.frozen sp.variant frozen variant
  facts : Color.Facts o frozen variant next o.finish
  frozenRead : ReadEffect Color.keep sp.frozen.frame sp.frozen.state frozen.state
  variantRead : ReadEffect Color.keep sp.variant.frame sp.variant.state variant.state
  lower : b.cursor+1 ≤ next
  upper : next ≤ o.finish
  result :
    (∃ restF restV, frozen.todo = .stmt (.ret [.lit (u32 4)]) :: restF ∧ variant.todo = .stmt (.ret [.lit (u32 4)]) :: restV) ∨
    (∃ closed : Bool, frozen.frame.read frozen.state "closed@2835" = .ok (.bool closed) ∧
      variant.frame.read variant.state "closed@2835" = .ok (.bool closed) ∧
      frozen.todo = .stmt (after false) :: Identifier.commitRest false o b ∧
      variant.todo = .stmt (after true) :: Identifier.commitRest true o b)

def LoopReplay : Prop :=
  ∀ (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (q : Point o b r .stringLiteral (arm false .stringLiteral) (arm true .stringLiteral)) (sp : SetupPoint q),
    Nonempty (LoopPoint sp)

theorem loop_coordinates (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (q : Point o b r .stringLiteral (arm false .stringLiteral) (arm true .stringLiteral))
    (path : PairedPath o q.frozen q.variant f v) (facts : Color.Facts o f v next o.finish)
    (readF : ReadEffect Color.keep q.frozen.frame q.frozen.state f.state)
    (readV : ReadEffect Color.keep q.variant.frame q.variant.state v.state) :
    Inputs f (Color.coordinates b.cursor next o.finish o.initial.base) ∧
      Inputs v (Color.coordinates b.cursor next o.finish o.initial.base) := by
  have heldF := Color.held_after q.frozenReads path.frozen.frame readF
  have heldV := Color.held_after q.variantReads path.variant.frame readV
  have base := ScanDecimal.invariant_bounds q.sync.frozenInv
  constructor
  · intro nv member
    simp only [Color.coordinates,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · exact facts.frozen.inputs _ (by simp [ScanSplit.Quoted.colorEnv])
    · exact heldF _ (by simp [Identifier.carry])
    · exact heldF _ (by simp [Identifier.carry])
    · simpa only [base.2.2.2.2] using heldF ("bad_col@1360",u32 (b.cursor-b.current.base+1)) (by simp [Identifier.carry])
  · intro nv member
    simp only [Color.coordinates,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · exact facts.variant.inputs _ (by simp [ScanProgress.Decimal.env])
    · exact heldV _ (by simp [Identifier.carry])
    · exact heldV _ (by simp [Identifier.carry])
    · simpa only [base.2.2.2.2] using heldV ("bad_col@1360",u32 (b.cursor-b.current.base+1)) (by simp [Identifier.carry])

end S4Shape.V2.ScanJoint.Quoted.StringLiteral
