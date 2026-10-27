import SInline.ScanControl
import SInline.CorePureControl

-- @ref LLP 0002.003#118-s4-the-route — embed existing finite scalar certificates once before using the actual inlined caller path.
namespace SInline.ScanScalar
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape.V2.ScanProgress
theorem pair (o : S4Shape.V2.ScanProgress.Origin) (entry f v : Config)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (live : LiveFrame inlineScan v)
    (sync : Sync o f (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state v) current cursor)
    (cumulative : Effect inlineScan entry v (scanWrites o.af o.initial o.start o.finish) scanMutable)
    (protects : ∀ name ∈ Scan.scanKeep, name ∈ readonly)
    (agreeF : Agrees f.frame f.state envF) (agreeV : Agrees v.frame v.state envV)
    (todoF : f.todo = .stmt codeF :: restF) (todoV : v.todo = .stmt (ScanCode.rewrite codeV) :: restV)
    (execF : Symbolic.exec LaserFragment.fn_934.locals readonly Symbolic.noLengths envF codeF = .ok (outF,none))
    (execV : Symbolic.exec S4Shape.V2.shapeScan.locals readonly Symbolic.noLengths envV codeV = .ok (outV,none)) :
    ∃ t u, ScanRelation.PairedPath o f v t u ∧
      Sync o t (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state u) current cursor ∧
      LiveFrame inlineScan u ∧
      Effect inlineScan entry u (scanWrites o.af o.initial o.start o.finish) scanMutable ∧
      Agrees t.frame t.state outF ∧ Agrees u.frame u.state outV ∧
      t.todo = restF ∧ u.todo = restV ∧
      (∀ name ∈ readonly, t.frame.read t.state name = f.frame.read f.state name) ∧
      (∀ name ∈ readonly, u.frame.read u.state name = v.frame.read v.state name) := ScanControl.pair o entry f v originFrame entryLive live sync cumulative protects agreeF agreeV todoF todoV
  (CorePureControl.execute _ _ _ _ _ none execF) (CorePureControl.execute _ _ _ _ _ none execV)
#print axioms pair
end SInline.ScanScalar
