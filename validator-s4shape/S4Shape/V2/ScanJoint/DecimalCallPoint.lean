import S4Shape.V2.ScanJoint.DecimalOverflowStart
import S4Shape.V2.ScanJoint.Decimal
import S4Shape.V2.ScanJoint.EffectCandidate
import S4Shape.Callee.HelperRows

-- @ref LLP 0002.003#118-s4-the-route — retain the real number call, resource admission, caller coordinates and ordered empty prefix trace.
namespace S4Shape.V2.ScanJoint.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanProgress (BodyPoint LoadedPoint)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def callRest (variant : Bool) (o : ScanProgress.Origin) (b : BodyPoint o) : List Task :=
  .stmt (overflowCopy variant) :: .branch (overflowTest variant) (.ret [.lit (u32 3)]) .skip ::
    .stmt (kind variant) :: Identifier.commitRest variant o b

structure CallPoint (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (entry : EntryPoint o b r) (np : NumberPoint o b r entry) where
  frozen : Config
  variant : Config
  path : PairedPath o np.frozen np.variant frozen variant
  frozenLive : LiveFrame LaserFragment.fn_934 frozen
  variantLive : LiveFrame shapeScan variant
  invariant : ScanInvariant o.af frozen o.initial b.current o.start o.finish np.next o.available
  frozenEffect : Effect LaserFragment.fn_934 entry.frozen frozen (fun _ => False)
  variantEffect : Effect shapeScan entry.variant variant (fun _ => False)
  frozenKnown : Inputs frozen (ScanDecimal.tokenEnv b.cursor np.next o.finish o.initial.base)
  variantKnown : Inputs variant (ScanDecimal.tokenEnv b.cursor np.next o.finish o.initial.base)
  frozenArgs : Inputs frozen [("$callArgument204",u64 b.cursor),("$callArgument205",u64 np.next)]
  variantArgs : Inputs variant [("begin@1610",u64 b.cursor),("i@1393",u64 np.next)]
  number : NumberSlice o.af frozen.state.mem b.cursor np.next
  frozenTodo : frozen.todo = .stmt (overflowCall false) :: callRest false o b
  variantTodo : variant.todo = .stmt (overflowCall true) :: callRest true o b

theorem call_point (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (entry : EntryPoint o b r) (np : NumberPoint o b r entry) (accepted : np.exponent = true) :
    Nonempty (CallPoint o b r entry np) := by
  have inputF : Inputs np.frozen (overflowInput b.cursor np.next) := by
    intro nv member
    simp only [overflowInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl
    · simpa only [accepted] using np.frozenExponent ("exponent@2293",.bool np.exponent) (by simp)
    · exact np.frozenKnown _ (by simp [ScanDecimal.tokenEnv,ScanDecimal.numberEnv])
    · exact np.frozenKnown _ (by simp [ScanDecimal.tokenEnv,ScanDecimal.numberEnv])
  have inputV : Inputs np.variant (overflowInput b.cursor np.next) := by
    intro nv member
    simp only [overflowInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl
    · simpa only [accepted] using np.variantExponent ("exponent@2293",.bool np.exponent) (by simp)
    · exact np.variantKnown _ (by simp [ScanDecimal.tokenEnv,ScanDecimal.numberEnv])
    · exact np.variantKnown _ (by simp [ScanDecimal.tokenEnv,ScanDecimal.numberEnv])
  obtain ⟨f,pathF,liveF,frameF,localF,agreeF,todoF⟩ := overflow_to_call false
    (p := lexerS3) (a := o.af) (Split.live_after entry.sync.frozenLive np.replay.frozenEffect) inputF np.replay.frozenTodo
  obtain ⟨v,pathV,liveV,frameV,localV,agreeV,todoV⟩ := overflow_to_call true
    (p := shapeProgram) (a := o.av) (Split.live_after entry.sync.variantLive np.replay.variantEffect) inputV np.replay.variantTodo
  have names (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) : name ∈ tailKeep :=
    List.mem_append_left _ (List.mem_append_left _ (Scan.scan_readonly ▸ member))
  have effectF := effect_of_local (Split.live_after entry.sync.frozenLive np.replay.frozenEffect)
    frameF pathF.callers (localF.restrict names)
  have effectV := effect_of_local (Split.live_after entry.sync.variantLive np.replay.variantEffect)
    frameV pathV.callers (localV.restrict (by intro name member; apply names name; rwa [ScanProgress.params_eq] at member))
  have inv := Scan.invariant_of_local np.invariant frameF (localF.restrict (fun _ h => List.mem_append_left _ h))
  have knownF := ScanDecimal.preserved_inputs frameF (ReadEffect.localUpdate localF) np.frozenKnown ScanDecimal.token_stable_names
  have knownV := ScanDecimal.preserved_inputs frameV (ReadEffect.localUpdate localV) np.variantKnown ScanDecimal.token_stable_names
  refine ⟨⟨f,v,paired_read pathF pathV effectF effectV,liveF,liveV,inv,
    np.replay.frozenEffect.trans effectF,np.replay.variantEffect.trans effectV,knownF,knownV,?_,?_,?_,?_,?_⟩⟩
  · intro nv member
    simp only [List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl <;> exact agreeF _ _ rfl
  · intro nv member
    simp only [List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl <;> exact agreeV _ _ rfl
  · rw [localF.2.1]
    exact np.number accepted
  · simpa only [entry.frozenTodo,callRest,kind,Bool.false_eq_true,ite_false] using todoF
  · simpa only [entry.variantTodo,callRest,kind,ite_true] using todoV

#print axioms call_point
end S4Shape.V2.ScanJoint.Decimal
