import S4Shape.V2.ScanValues

-- @ref LLP 0002.003#118-s4-the-route — pin every concrete return before proving control replay over the quoted callers.
namespace S4Shape.V2.ScanValues
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

/-- Syntactic coordinates in the two fixed bodies. This is a projection, not a
checker for the generator or a proposed optimizer correctness theorem. -/
def subtree : Stmt → List Char → Stmt
  | s, [] => s
  | .seq a _, 'L' :: rest => subtree a rest
  | .seq _ b, 'R' :: rest => subtree b rest
  | .ite p _ _ _, 'P' :: rest => subtree p rest
  | .ite _ _ y _, 'T' :: rest => subtree y rest
  | .ite _ _ _ n, 'F' :: rest => subtree n rest
  | .while p _ _ _, 'P' :: rest => subtree p rest
  | .while _ _ _ b, 'B' :: rest => subtree b rest
  | _, _ => .skip

inductive ReturnSite where
  | success | numberOverflow | escapeEnd | escapeNewline
  | stringUnclosed | templateFailure | colorFailure | punctuationFailure
  deriving DecidableEq, Repr

def ReturnSite.path : ReturnSite → String
  | .success => "RR"
  | .numberOverflow => "RLBRLRLLFTRLRT"
  | .escapeEnd => "RLBRLRLLFFTRLRBRRRRTLLLT"
  | .escapeNewline => "RLBRLRLLFFTRLRBRRRRTRRRRT"
  | .stringUnclosed => "RLBRLRLLFFTRRLT"
  | .templateFailure => "RLBRLRLLFFFTRLLRT"
  | .colorFailure => "RLBRLRLLFFFFTRRLRT"
  | .punctuationFailure => "RLBRLRLLFFFFFLRRRT"

def ReturnSite.code : ReturnSite → Nat
  | .success => 0
  | .numberOverflow => 3
  | .escapeEnd | .escapeNewline => 4
  | .stringUnclosed => 5
  | .templateFailure => 6
  | .colorFailure | .punctuationFailure => 7

theorem frozen_return_site (site : ReturnSite) :
    subtree LaserFragment.fn_934.body site.path.toList = .ret [.lit (u32 site.code)] := by
  cases site <;> rfl

theorem literal_return_site (site : ReturnSite) :
    subtree shapeScan.body site.path.toList = .ret [.lit (u32 site.code)] := by
  cases site <;> rfl

/-- The pending task matches a concrete site's literal. Sites sharing a code
share this predicate; it does not recover unique trace ancestry. No execution
is selected: callers apply it to their given PairedRuns endpoints. -/
def AtReturnSite (body : Stmt) (c : Config) (site : ReturnSite) : Prop :=
  ∃ rest, c.todo = .stmt (subtree body site.path.toList) :: rest

theorem returned_values_at_site
    (segment : Segment p body c .returned values t n)
    (atSite : AtReturnSite body t site)
    (code : subtree body site.path.toList = .ret [.lit (u32 site.code)]) :
    values = [u32 site.code] := by
  obtain ⟨rest,atSite⟩ := atSite
  rw [code] at atSite
  cases segment with
  | returned path pending scope evaluated =>
    have same := List.cons.inj (pending.symm.trans atSite)
    cases same.1
    exact (Except.ok.inj evaluated).symm

/-- The remaining return obligation is a pending-task replay. It has no
value-equality conjunct and retains every original paired-run quantifier. -/
def ScanReturnSitesMatch : Prop :=
  AtEntries LaserFragment.fn_934 shapeScan ScanPre (fun af av c d _ =>
    ∀ runs : PairedRuns LaserFragment.fn_934 shapeScan af av c d,
      ∃ site, AtReturnSite LaserFragment.fn_934.body runs.frozenExit site ∧
        AtReturnSite shapeScan.body runs.variantExit site)

theorem scan_return_values_of_sites (sites : ScanReturnSitesMatch) : ScanReturnValues := by
  intro af av c d pre entries same contract pools runs
  obtain ⟨site,frozen,variant⟩ := sites af av c d pre entries same contract pools runs
  exact (returned_values_at_site runs.frozenRun frozen (frozen_return_site site)).trans
    (returned_values_at_site runs.variantRun variant (literal_return_site site)).symm

#print axioms frozen_return_site
#print axioms literal_return_site
#print axioms scan_return_values_of_sites
end S4Shape.V2.ScanValues
