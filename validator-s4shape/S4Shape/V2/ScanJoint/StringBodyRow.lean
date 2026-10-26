import S4Shape.V2.ScanJoint.StringEmpty

-- @ref LLP 0002.003#115-for-ccheever — the only string residual is one finite body iteration, including its break/refusal continuation.
namespace S4Shape.V2.ScanJoint.Quoted.StringLiteral
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules

def Stopped (tailF tailV : List Task) (f v : Config) : Prop :=
  (∃ restF restV, f.todo = .stmt (.ret [.lit (u32 4)]) :: restF ∧ v.todo = .stmt (.ret [.lit (u32 4)]) :: restV) ∨
    ∃ closed : Bool, f.frame.read f.state "closed@2835" = .ok (.bool closed) ∧
      v.frame.read v.state "closed@2835" = .ok (.bool closed) ∧ f.todo = tailF ∧ v.todo = tailV

structure Iteration (o : ScanProgress.Origin) (f v : Config) (pos : Nat) (tailF tailV : List Task) where
  frozen : Config
  variant : Config
  next : Nat
  path : PairedPath o f v frozen variant
  facts : Color.Facts o frozen variant next o.finish
  frozenRead : ReadEffect Color.keep f.frame f.state frozen.state
  variantRead : ReadEffect Color.keep v.frame v.state variant.state
  advance : pos < next
  bound : next ≤ o.finish
  result :
    (frozen.frame.read frozen.state "closed@2835" = .ok (.bool false) ∧
      variant.frame.read variant.state "closed@2835" = .ok (.bool false) ∧
      frozen.todo = .loopNext ScanSplit.Quoted.quotePrep ScanSplit.Quoted.quoteCondition ScanSplit.Quoted.quoteAnnotation ScanSplit.Quoted.quoteBody [o.finish-pos] :: tailF ∧
      variant.todo = .loopNext prep condition annotation body [o.finish-pos] :: tailV) ∨
    Stopped tailF tailV frozen variant

/-- The source body already has ten checked finite cases. This residual asks
for their actual paired replay; it contains no loop iteration or emit call. -/
def BodyReplay : Prop :=
  ∀ (o : ScanProgress.Origin) (f v : Config) (pos : Nat) (tailF tailV : List Task),
    Facts o f v pos → pos < o.finish → o.finish ≤ o.af.n →
    f.todo = .stmt ScanSplit.Quoted.quoteBody ::
      .loopNext ScanSplit.Quoted.quotePrep ScanSplit.Quoted.quoteCondition ScanSplit.Quoted.quoteAnnotation ScanSplit.Quoted.quoteBody [o.finish-pos] :: tailF →
    v.todo = .stmt body :: .loopNext prep condition annotation body [o.finish-pos] :: tailV →
    Nonempty (Iteration o f v pos tailF tailV)

end S4Shape.V2.ScanJoint.Quoted.StringLiteral
