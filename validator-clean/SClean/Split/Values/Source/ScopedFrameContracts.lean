/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedFrameContracts.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.PublicSegments
import S4Homes.R3.Contracts

/-!
[inferred] Frame rows retain public scope while preserving the existing
ReturnReady and full home-relation interfaces.
-- @ref LLP 0002.003#118-s4-the-route — expose scoped call and return obligations for finite-run composition.
-/
namespace SClean.Split.Values.Source.ScopedFrames
open SPromote
open Validator Showcase.FragmentV1 Lower.FragmentV1
def CallEntryCorrect (frame codeBase : Addr) (p : Program) (image : Image) : Prop :=
  ∀ a ir next s destinations callee args site tail,
    S4Homes.StateRel p image a ir s → ir.todo = .stmt (.call destinations callee args site) :: tail →
    prepareCall p {ir with todo := tail} destinations callee args = .ok next →
    SafeTransition p a ir.state next.state →
    ∃ t, PublicSegments.Segment image frame codeBase s t ∧ S4Homes.StateRel p image a next t

def ExplicitReturnCorrect (frame codeBase : Addr) (p : Program) (image : Image) : Prop :=
  ∀ a ir next s expressions values tail,
    S4Homes.StateRel p image a ir s → ir.todo = .stmt (.ret expressions) :: tail →
    evalList ir.frame ir.state expressions = .ok values →
    returnValues {ir with todo := tail} values = .ok (.next next) →
    SafeTransition p a ir.state next.state →
    ∃ t, PublicSegments.Segment image frame codeBase s t ∧ S4Homes.R3.ReturnReady p image a ir next t

def ImplicitReturnCorrect (frame codeBase : Addr) (p : Program) (image : Image) : Prop :=
  ∀ a ir next s, S4Homes.StateRel p image a ir s → ir.todo = [] → ir.frame.results = [] →
    returnValues ir [] = .ok (.next next) → SafeTransition p a ir.state next.state →
    ∃ t, PublicSegments.Segment image frame codeBase s t ∧ S4Homes.R3.ReturnReady p image a ir next t

def ReturnResumeCorrect (frame codeBase : Addr) (p : Program) (image : Image) : Prop :=
  ∀ a ir next s, S4Homes.R3.ReturnReady p image a ir next s → SafeTransition p a ir.state next.state →
    ∃ t, PublicSegments.Segment image frame codeBase s t ∧ S4Homes.StateRel p image a next t

end SClean.Split.Values.Source.ScopedFrames
