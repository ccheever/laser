import S4Shape.V2.ScanJoint.TemplateTailCode

-- @ref LLP 0002.003#115-for-ccheever — isolate the allocating, writing template callee behind its actual paired call and resumed caller relation.
namespace S4Shape.V2.ScanJoint.Quoted.Template
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress (BodyPoint LoadedPoint Sync)

structure ReturnedData {o : ScanProgress.Origin} {b : BodyPoint o} {r : LoadedPoint o b}
    {q : Point o b r .template (arm false .template) (arm true .template)} (tp : CallPoint q) (f v : Config) where
  tag : Bool
  payload : Nat
  sync : Sync o f v b.current b.cursor
  frozenKnown : Inputs f (Color.coordinates b.cursor b.cursor o.finish o.initial.base)
  variantKnown : Inputs v (Color.coordinates b.cursor b.cursor o.finish o.initial.base)
  frozenResult : Inputs f (ScanSplit.Quoted.templateResultEnv tag payload b.cursor o.finish)
  variantResult : Inputs v (ScanSplit.Quoted.templateResultEnv tag payload b.cursor o.finish)
  positive : tag = true → b.cursor < payload ∧ payload ≤ o.finish
  frozenTodo : f.todo = .stmt (copies false) :: .stmt (post false) :: Identifier.commitRest false o b
  variantTodo : v.todo = .stmt (copies true) :: .stmt (post true) :: Identifier.commitRest true o b

/-- The actual call, its ordered writes, and its resumed caller. Derived in
TemplateCalls from prepared calls and nested CallSites; no EntryPair is constructed. -/
def Invocation : Prop :=
  ∀ (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (q : Point o b r .template (arm false .template) (arm true .template)) (tp : CallPoint q),
    ∃ f v, PairedPath o tp.frozen tp.variant f v ∧ Nonempty (ReturnedData tp f v)

end S4Shape.V2.ScanJoint.Quoted.Template
