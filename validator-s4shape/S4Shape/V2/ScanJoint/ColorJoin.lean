import S4Shape.V2.ScanJoint.ColorPostPoint
import S4Shape.V2.ScanJoint.Quoted
import S4Shape.V2.ScanJoint.EffectCandidate

-- @ref LLP 0002.003#115-for-ccheever — only the finite color acceptance code remains; refusal and the common emit join are proved here.
namespace S4Shape.V2.ScanJoint.Quoted.Color
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open ScanProgress (BodyPoint LoadedPoint)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

structure PostData {o : ScanProgress.Origin} {b : BodyPoint o} {r : LoadedPoint o b}
    {q : Point o b r .color (arm false .color) (arm true .color)} (pp : PostPoint q) (f v : Config) : Prop where
  frozenEffect : Effect LaserFragment.fn_934 pp.frozen f (fun _ => False)
  variantEffect : Effect shapeScan pp.variant v (fun _ => False)
  invariant : ScanInvariant o.af f o.initial b.current o.start o.finish pp.next o.available
  frozenKnown : Inputs f (coordinates b.cursor pp.next o.finish o.initial.base)
  variantKnown : Inputs v (coordinates b.cursor pp.next o.finish o.initial.base)
  result :
    (∃ restF restV, f.todo = .stmt (.ret [.lit (u32 7)]) :: restF ∧ v.todo = .stmt (.ret [.lit (u32 7)]) :: restV) ∨
    (f.frame.read f.state "kind@1773" = .ok (u32 5) ∧ v.frame.read v.state "kind@1773" = .ok (u32 5) ∧
      f.todo = Identifier.commitRest false o b ∧ v.todo = Identifier.commitRest true o b)

/-- No emit or loop-back execution is contained in this residual. It starts
at the exact count/at-lookahead code after the paired hex loop. -/
def PostReplay : Prop :=
  ∀ (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (q : Point o b r .color (arm false .color) (arm true .color)) (pp : PostPoint q),
    ∃ f v, PairedPath o pp.frozen pp.variant f v ∧ PostData pp f v

theorem extras_of_coordinates (known : Inputs f (coordinates begin next finish base))
    (kind : f.frame.read f.state "kind@1773" = .ok (u32 5)) :
    Inputs f (ScanSplit.Commit.extras next begin finish 5 (begin-base+1)) := by
  intro nv member
  simp only [ScanSplit.Commit.extras,List.mem_cons,List.mem_nil_iff,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl
  all_goals first | exact kind | exact known _ (by simp [coordinates])

theorem color_of_post (emit : EmitRefines) (emits : EmitCalls) (row : PostReplay) : ArmReplay .color := by
  intro o b r q
  obtain ⟨pp⟩ := post_point o b r q
  obtain ⟨f,v,path,data⟩ := row o b r q pp
  have effectF := pp.frozenEffect.trans data.frozenEffect
  have effectV := pp.variantEffect.trans data.variantEffect
  have prefix_ := pp.path.trans path
  rcases data.result with ⟨restF,restV,todoF,todoV⟩ | ⟨kindF,kindV,todoF,todoV⟩
  · exact Or.inl ⟨f,v,prefix_,finish_after_read_effects q.sync .colorFailure effectF effectV todoF todoV⟩
  · obtain ⟨candidate,atF,atV⟩ := candidate_of_effect o b r q.sync effectF effectV data.invariant
      (extras_of_coordinates data.frozenKnown kindF) (extras_of_coordinates data.variantKnown kindV)
      pp.lower pp.upper (by decide) todoF todoV
    obtain ⟨h,committed,larger⟩ := commit_pair emit emits o b r candidate
    rw [atF,atV] at committed
    exact Or.inr ⟨h,prefix_.trans committed,larger⟩

#print axioms color_of_post
end S4Shape.V2.ScanJoint.Quoted.Color

namespace S4Shape.V2.ScanJoint.Quoted
structure Subrows : Prop where
  stringLiteral : S4Shape.V2.EmitRefines → ArmReplay .stringLiteral
  template : S4Shape.V2.EmitRefines → ArmReplay .template
  colorPost : Color.PostReplay

def Subrows.rows (subrows : Subrows) (emits : EmitCalls) (emit : S4Shape.V2.EmitRefines) : Rows where
  stringLiteral := subrows.stringLiteral emit
  template := subrows.template emit
  color := Color.color_of_post emit emits subrows.colorPost

end S4Shape.V2.ScanJoint.Quoted
