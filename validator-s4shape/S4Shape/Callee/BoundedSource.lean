import S4Shape.Callee.OrdinaryRows
import S4Shape.Callee.ScopeReturn

-- @ref LLP 0002.003#118-s4-the-route — separate source syntax coverage inside a frozen run from the local prefix-bound obligation.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

/-- The remaining source-only inversion/provenance row, restricted to prefixes
strictly inside an actual frozen summary. Safe logged accesses and write bounds
then follow from FrozenPrefixes. No target state or execution appears here. -/
def BoundedOrdinarySource (fn : Function) (a : EntryInput) (entry : Config)
    (footprint : Addr → Prop) (mutable : List Name) : Prop :=
  ∀ (run : FrozenRun fn a entry footprint mutable) count n c t final active,
    Steps lexerS3 count {entry with todo := .stmt fn.body :: entry.todo} c →
    count < run.count → c.frame = entry.frame → c.callers = entry.callers →
    active ≠ [] → c.todo = active ++ entry.todo → TasksSupported fn active →
    ¬ CallHead c → step lexerS3 c = .next t → Steps lexerS3 n t final →
    (final.frame = entry.frame ∧ final.callers = entry.callers ∧
      ∃ es rest, final.todo = .stmt (.ret es) :: rest) →
    ∃ sf after_, OrdinaryStep fn a footprint mutable c.frame c.state active sf after_ ∧ after_ ≠ []

theorem ordinarySource_of_bound_coverage (writes : EntryInput → Config → Addr → Prop)
    (mutable : List Name) (i : Invocation q fn fn P)
    (frozen : FrozenReturns fn P writes mutable)
    (bound : LocalPrefixBound writes mutable i)
    (coverage : BoundedOrdinarySource fn i.af i.frozen (writes i.af i.frozen) mutable) :
    OrdinarySource fn i.af i.frozen (writes i.af i.frozen) mutable := by
  obtain ⟨run⟩ := frozen i.af i.frozen i.pre
  intro count n c t final active reached frame callers nonempty todo support noCall next suffix_ stopped
  exact coverage run count n c t final active reached
    (bound run count n c t final reached frame callers noCall next suffix_ stopped)
    frame callers nonempty todo support noCall next suffix_ stopped

theorem internal_replay_of_bound_coverage (interface : SameInterface q)
    (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (i : Invocation q fn fn P) (frozen : FrozenReturns fn P writes mutable)
    (regions : UsedRegions i) (bound : LocalPrefixBound writes mutable i)
    (coverage : BoundedOrdinarySource fn i.af i.frozen (writes i.af i.frozen) mutable) :
    InternalReplay lexerS3 q i.av (Sync writes mutable i) (LocalStop i) :=
  internal_replay_of_source interface regions
    (ordinarySource_of_bound_coverage writes mutable i frozen bound coverage)

#print axioms internal_replay_of_bound_coverage
end S4Shape.Callee
