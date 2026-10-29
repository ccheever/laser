import SShape.Split.Values.Demand
import SPromote.ScalarFrame

/-!
[inferred] Equal live values suffice for an unchanged scalar instruction;
the flags read by a select are included in the checked use set.
-- @ref LLP 0002.003#34-producers — interpret liveness on actual scalar execution.
-/
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

abbrev view := SPromote.WordView.view 0 (0 : Addr)
def LiveEq (live : List Nat) (source target : Arm64.State) : Prop :=
  ∀ q ∈ live, view source q = view target q

def ordinaryLive (index : Nat) : List Nat := (demand index).live.filter (fun q => q != 30)

theorem LiveEq.restrict {before after : List Nat} {source target : Arm64.State}
    (equal : LiveEq before source target) (subset : ∀ q ∈ after, q ∈ before) : LiveEq after source target :=
  fun q member => equal q (subset q member)

theorem LiveEq.register {live : List Nat} {source target : Arm64.State}
    (equal : LiveEq live source target) (r : Fin 31) (member : r.val ∈ live) : source.x r = target.x r := by
  simpa only [view,SPromote.WordView.view,r.isLt,↓reduceDIte,Fin.eta] using equal r.val member

theorem LiveEq.flags {live : List Nat} {source target : Arm64.State}
    (equal : LiveEq live source target) (member : 32 ∈ live) : source.flags = target.flags :=
  SPromote.WordView.flagsWord_injective _ _ (equal 32 member)

theorem LiveEq.inputs {live : List Nat} {source target : Arm64.State}
    (equal : LiveEq live source target) (uses : List Nat) (subset : ∀ q ∈ uses, q ∈ live) :
    SPromote.PureSound.EqualInputs uses source target :=
  ⟨fun r member => equal.register r (subset r.val member),fun member => equal.flags (subset 32 member)⟩

theorem scalar_live (before after : List Nat) (instruction : Instr) (summary : SPromote.Static.Effects)
    (source target : Arm64.State) (equal : LiveEq before source target)
    (checked : SPromote.Static.effects instruction = some summary)
    (eligible : SPromote.PureSound.supported instruction = true)
    (inputs : ∀ q ∈ summary.uses, q ∈ before)
    (carried : ∀ q ∈ after, q ∉ summary.definitions → q ∈ before)
    (stack : source.sp = target.sp) :
    LiveEq after (Arm64.exec instruction source) (Arm64.exec instruction target) := by
  exact SPromote.ScalarFrame.pure_related 0 0 id before after instruction summary checked eligible source target equal
    (fun _ _ => rfl) carried
    (fun _ _ q _ different => different)
    (fun _ => equal.inputs summary.uses inputs) stack

#print axioms scalar_live
end SShape.Split.Values
